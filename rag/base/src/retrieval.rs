use std::path::{absolute, Path};
use std::sync::Arc;
use std::time::Instant;
use anyhow::{anyhow, Context, Result};
use serde_json::Value::{Object, String as JsonString};
use serde_json::{json, Map, Value};
use tokio::task::spawn_blocking;
use crate::core::engine::{ExecutionMode, QueryExecutor};
use crate::core::layer::LayerStage::{Enrich, Generate, Postprocess};
use crate::core::layer::{LayerStatus, QueryOptions, QueryProgress};
use crate::core::persistence::PersistenceManager;
use crate::core::query::Query;
use crate::core::registry::LayerRegistry;
use crate::layers::dir_cache::PathFilter;
use crate::layers::glob_layer::GlobLayer;
use crate::layers::grep_layer::GrepLayer;
use crate::layers::merge_layer::MergeLayer;
use crate::layers::resident::ResidentLayer;
use crate::layers::trigram::TrigramLayer;
pub fn prepare_query(
    args: &[String],
    mut fields: Map<String, Value>,
    max_results: Option<u64>,
    precision: Option<u8>,
) -> Result<Query> {
    for item in args {
        let (key, value) = item
            .split_once('=')
            .ok_or_else(|| anyhow!("Invalid query field (expected key=value): {item}"))?;
        fields.insert(key.to_owned(), JsonString(value.to_owned()));
    }
    let mut query = Query::from_fields(fields);
    if let Some(max_results) = max_results {
        query.set("maxResults", json!(max_results));
    }
    if let Some(precision) = precision {
        query.set("precision", json!(precision));
    }
    query.precision()?;
    Ok(query)
}
fn build_default_registry() -> LayerRegistry {
    let mut registry = LayerRegistry::new();
    registry.register(Arc::new(GlobLayer::new())).expect("failed to register GlobLayer");
    registry.register(Arc::new(GrepLayer::new())).expect("failed to register GrepLayer");
    registry
        .register(Arc::new(TrigramLayer::new()))
        .expect("failed to register TrigramLayer");
    registry
        .register(Arc::new(ResidentLayer::default()))
        .expect("failed to register ResidentLayer");
    registry
        .register(Arc::new(MergeLayer::new()))
        .expect("failed to register MergeLayer");
    registry
}
fn status_to_json(s: &LayerStatus) -> Value {
    let stage = match s.stage {
        Generate => "generate",
        Enrich => "enrich",
        Postprocess => "postprocess",
    };
    json!(
        { "layer_id" : s.layer_id, "stage" : stage, "ran" : s.ran, "skipped" : s.skipped,
        "aborted" : s.aborted, "contributions" : s.contributions, "detail" : s.detail, }
    )
}
pub async fn execute(
    query: Query,
    mode: ExecutionMode,
    root: Option<&Path>,
    resident_model: Option<&Path>,
    filter: PathFilter,
) -> Result<Value> {
    let retrieval = Retrieval::new();
    let output = retrieval
        .execute_with_progress(query, mode, root, resident_model, filter, None)
        .await;
    spawn_blocking(move || drop(retrieval)).await?;
    output
}
pub(crate) struct Retrieval {
    execution: QueryExecutor,
}
impl Retrieval {
    pub(crate) fn new() -> Self {
        Self {
            execution: QueryExecutor::new(build_default_registry()),
        }
    }
    pub(crate) async fn execute_with_progress(
        &self,
        mut query: Query,
        mode: ExecutionMode,
        root: Option<&Path>,
        resident_model: Option<&Path>,
        filter: PathFilter,
        progress: Option<QueryProgress>,
    ) -> Result<Value> {
        let started = Instant::now();
        let options = QueryOptions {
            resident_model: resident_model
                .map(absolute)
                .transpose()
                .context("Resolving Resident model directory")?,
            filter: Some(filter),
            progress: progress.clone(),
        };
        let persistence = PersistenceManager::new(root)?;
        query.set_document_root(persistence.root.clone());
        let layers_started = Instant::now();
        let result = self.execution.run(query, &persistence, mode, &options).await;
        let shutdown_started = Instant::now();
        drop(persistence);
        drop(options);
        let output_started = Instant::now();
        let output = result
            .map(|(result_set, statuses)| {
                let results: Vec<_> = result_set
                    .entries()
                    .iter()
                    .map(|e| Object(e.to_dict()))
                    .collect();
                let layers: Vec<_> = statuses.iter().map(status_to_json).collect();
                json!({ "results" : results, "layers" : layers })
            });
        if let Some(report) = progress {
            let finished = Instant::now();
            report(
                format_args!(
                    "Retrieval timings: total_us={} setup_us={} layers_us={} shutdown_us={} output_us={}",
                    finished.duration_since(started).as_micros(), layers_started
                    .duration_since(started).as_micros(), shutdown_started
                    .duration_since(layers_started).as_micros(), output_started
                    .duration_since(shutdown_started).as_micros(), finished
                    .duration_since(output_started).as_micros(),
                ),
            );
        }
        output
    }
}
