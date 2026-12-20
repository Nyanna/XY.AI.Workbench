//! Orchestrator (engine) of the RAG engine.
//!
//! Builds the list of active layers per query, determines their topology
//! and runs them either sequentially or in a fork/join model. Also manages
//! the global control flow for background activity of the layers.
use std::collections::HashMap;
use std::sync::Arc;
use anyhow::Result;
use futures::future::join_all;
use tokio::spawn;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use crate::core::executor::CpuExecutor;
use crate::core::persistence::PersistenceManager;
use crate::core::query::Query;
use crate::core::registry::LayerRegistry;
use crate::core::result::ResultSet;
use crate::core::topology::build_levels;
use self::ExecutionMode::Parallel;
use crate::core::layer::{
    BackgroundContext, Layer, LayerContext, LayerStatus, QueryOptions,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    Sequential,
    Parallel,
}
impl ExecutionMode {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "sequential" => Some(Self::Sequential),
            "parallel" => Some(Self::Parallel),
            _ => None,
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sequential => "sequential",
            Self::Parallel => "parallel",
        }
    }
}
/// Connects registry, persistence and topology execution.
///
/// Used both as a library (`Engine::run_query`) and instantiated on-demand
/// by the CLI.
pub struct Engine {
    execution: QueryExecutor,
    pub persistence: Arc<PersistenceManager>,
    pub mode: ExecutionMode,
    cancel_tokens: HashMap<String, CancellationToken>,
    background_tasks: HashMap<String, JoinHandle<()>>,
}
pub(crate) struct QueryExecutor {
    registry: LayerRegistry,
    cpu: Arc<CpuExecutor>,
}
impl QueryExecutor {
    pub(crate) fn new(registry: LayerRegistry) -> Self {
        Self {
            registry,
            cpu: Arc::new(CpuExecutor::new().expect("failed to initialize CPU executor")),
        }
    }
    fn active_layers(&self, query: &Query) -> Vec<Arc<dyn Layer>> {
        self.registry.iter().filter(|layer| layer.applies(query)).cloned().collect()
    }
    pub(crate) async fn run(
        &self,
        query: Query,
        persistence: &PersistenceManager,
        mode: ExecutionMode,
        options: &QueryOptions,
    ) -> Result<(ResultSet, Vec<LayerStatus>)> {
        let result_set = ResultSet::new();
        let levels = build_levels(&self.active_layers(&query))?;
        let mut statuses = Vec::new();
        for level in levels {
            let run = |layer| {
                self.run_layer(layer, &query, &result_set, persistence, options)
            };
            if mode == Parallel && level.len() > 1 {
                for status in join_all(level.into_iter().map(run)).await {
                    statuses.push(status?);
                }
            } else {
                for layer in level {
                    statuses.push(run(layer).await?);
                }
            }
        }
        Ok((result_set, statuses))
    }
    async fn run_layer(
        &self,
        layer: Arc<dyn Layer>,
        query: &Query,
        result_set: &ResultSet,
        persistence: &PersistenceManager,
        options: &QueryOptions,
    ) -> Result<LayerStatus> {
        let ctx = LayerContext {
            query: query.clone(),
            storage: persistence.layer_storage(layer.id())?,
            shared_index: persistence.shared_index.clone(),
            cpu: self.cpu.clone(),
            options: options.clone(),
        };
        Ok(layer.run(query, result_set, &ctx).await)
    }
}
impl Engine {
    pub fn new(
        registry: LayerRegistry,
        persistence: PersistenceManager,
        mode: ExecutionMode,
    ) -> Self {
        Self {
            execution: QueryExecutor::new(registry),
            persistence: Arc::new(persistence),
            mode,
            cancel_tokens: HashMap::new(),
            background_tasks: HashMap::new(),
        }
    }
    pub fn active_layers(&self, query: &Query) -> Vec<Arc<dyn Layer>> {
        self.execution.active_layers(query)
    }
    pub async fn run_query(
        &self,
        query: Query,
    ) -> Result<(ResultSet, Vec<LayerStatus>)> {
        self.run_query_with_options(query, &QueryOptions::default()).await
    }
    pub(crate) async fn run_query_with_options(
        &self,
        query: Query,
        options: &QueryOptions,
    ) -> Result<(ResultSet, Vec<LayerStatus>)> {
        self.execution.run(query, &self.persistence, self.mode, options).await
    }
    /// Starts the background activity of every layer (once, globally).
    ///
    /// Each layer decides for itself, based on its own implementation,
    /// whether it actually becomes active; the default is no activity.
    pub fn start_background(&mut self) {
        for layer in self.execution.registry.all() {
            let id = layer.id().to_string();
            if self.background_tasks.contains_key(&id) {
                continue;
            }
            let cancel = CancellationToken::new();
            self.cancel_tokens.insert(id.clone(), cancel.clone());
            let storage = match self.persistence.layer_storage(&id) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let shared_index = self.persistence.shared_index.clone();
            let cpu = self.execution.cpu.clone();
            let layer_clone = layer.clone();
            let handle = spawn(async move {
                let ctx = BackgroundContext {
                    storage,
                    shared_index,
                    cpu,
                };
                layer_clone.background(&ctx, cancel).await;
            });
            self.background_tasks.insert(id, handle);
        }
    }
    /// Waits until all background activity has finished.
    ///
    /// A CLI process calls this after all queries have returned, before it
    /// terminates.
    pub async fn wait_background(&mut self) {
        let handles: Vec<_> = self.background_tasks.drain().map(|(_, h)| h).collect();
        for h in handles {
            let _ = h.await;
        }
    }
    pub fn cancel_background(&self) {
        for token in self.cancel_tokens.values() {
            token.cancel();
        }
    }
    pub async fn shutdown(&mut self, cancel: bool) {
        if cancel {
            self.cancel_background();
        }
        self.wait_background().await;
    }
}
