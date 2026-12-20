use std::path::{absolute, Path};
use std::sync::Arc;
use anyhow::{anyhow, Context, Result};
use serde_json::Value::{Object, String as JsonString};
use serde_json::{json, Map, Value};
use tokio::task::spawn_blocking;
use crate::core::engine::{Engine, ExecutionMode};
use crate::core::layer::LayerStage::{Enrich, Generate, Postprocess};
use crate::core::layer::LayerStatus;
use crate::core::persistence::PersistenceManager;
use crate::core::query::Query;
use crate::core::registry::LayerRegistry;
use crate::layers::dir_cache::{DirCache, PathFilter};
use crate::layers::glob_layer::GlobLayer;
use crate::layers::grep_layer::GrepLayer;
use crate::layers::merge_layer::MergeLayer;
use crate::layers::resident::{ResidentLayer, ResidentProgress};
use crate::layers::trigram::TrigramLayer;
use std::time::Instant;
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
fn build_default_registry(
    resident: ResidentLayer,
    root: &Path,
    filter: &PathFilter,
) -> LayerRegistry {
    let cache = || DirCache::new(4096).with_filter(root.to_path_buf(), filter.clone());
    let mut registry = LayerRegistry::new();
    registry
        .register(Arc::new(GlobLayer::with_cache(cache())))
        .expect("failed to register GlobLayer");
    registry
        .register(Arc::new(GrepLayer::with_cache(cache())))
        .expect("failed to register GrepLayer");
    registry
        .register(Arc::new(TrigramLayer::with_cache(cache())))
        .expect("failed to register TrigramLayer");
    registry
        .register(Arc::new(resident.with_cache(cache())))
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
    execute_with_progress(query, mode, root, resident_model, filter, None).await
}
pub(crate) async fn execute_with_progress(
    mut query: Query,
    mode: ExecutionMode,
    root: Option<&Path>,
    resident_model: Option<&Path>,
    filter: PathFilter,
    progress: Option<ResidentProgress>,
) -> Result<Value> {
    let started = Instant::now();
    let resident = match resident_model {
        Some(model) => {
            ResidentLayer::for_model(
                absolute(model).context("Resolving Resident model directory")?,
            )
        }
        None => ResidentLayer::default(),
    };
    let persistence = PersistenceManager::new(root)?;
    query.set_document_root(persistence.root.clone());
    let registry = build_default_registry(
        resident.with_progress(progress.clone()),
        &persistence.root,
        &filter,
    );
    let mut engine = Engine::new(registry, persistence, mode);
    engine.start_background();
    let layers_started = Instant::now();
    let result = engine.run_query(query).await;
    let shutdown_started = Instant::now();
    engine.shutdown(result.is_err()).await;
    let dropped = spawn_blocking(move || drop(engine)).await;
    let output_started = Instant::now();
    let output = (|| {
        dropped?;
        let (result_set, statuses) = result?;
        let results: Vec<_> = result_set
            .entries()
            .iter()
            .map(|e| Object(e.to_dict()))
            .collect();
        let layers: Vec<_> = statuses.iter().map(status_to_json).collect();
        Ok(json!({ "results" : results, "layers" : layers }))
    })();
    if let Some(report) = progress {
        let finished = Instant::now();
        report(
            format_args!(
                "Retrieval timings: total_us={} setup_us={} layers_us={} shutdown_us={} output_us={}",
                finished.duration_since(started).as_micros(), layers_started
                .duration_since(started).as_micros(), shutdown_started
                .duration_since(layers_started).as_micros(), output_started
                .duration_since(shutdown_started).as_micros(), finished
                .duration_since(output_started).as_micros()
            ),
        );
    }
    output
}
