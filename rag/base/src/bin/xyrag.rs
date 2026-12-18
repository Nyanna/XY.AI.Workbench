//! CLI entry point of the xy.ai.rag engine (on-demand, no daemon).
use std::path::{absolute, Path, PathBuf};
use std::sync::Arc;
use anyhow::{anyhow, Context, Result};
use clap::Parser;
use serde_json::Value::{Object, String as JsonString};
use serde_json::{from_str, json, Map, Value};
use serde_yaml::Value::{Mapping, Sequence};
use serde_yaml::{to_string as to_yaml_string, to_value, Value as YamlValue};
use tokio::task::spawn_blocking;
use xy_ai_rag::core::engine::{Engine, ExecutionMode};
use xy_ai_rag::core::layer::LayerStage::{Enrich, Generate, Postprocess};
use xy_ai_rag::core::layer::LayerStatus;
use xy_ai_rag::core::persistence::PersistenceManager;
use xy_ai_rag::core::query::Query;
use xy_ai_rag::core::registry::LayerRegistry;
use xy_ai_rag::layers::dir_cache::{configure_global_filter, PathFilter};
use xy_ai_rag::layers::glob_layer::GlobLayer;
use xy_ai_rag::layers::grep_layer::GrepLayer;
use xy_ai_rag::layers::merge_layer::MergeLayer;
use xy_ai_rag::layers::resident::ResidentLayer;
use xy_ai_rag::layers::trigram::TrigramLayer;
#[derive(Parser, Debug)]
#[command(name = "xyrag", about = "xy.ai.rag - Layered Anytime Retrieval Engine")]
struct Cli {
    /// Query fields as key=value; query enables lexical search, semanticQuery enables Resident
    query: Vec<String>,
    /// Query as a JSON object
    #[arg(long = "json")]
    json_query: Option<String>,
    /// RAG root directory; storage lives at <root>/.xyrag (default: CWD)
    #[arg(long)]
    root: Option<String>,
    /// Execution model of the layer topology
    #[arg(long, default_value = "parallel")]
    mode: String,
    /// Comma-separated glob patterns; only matching names/paths are
    /// returned by searches (wins over --exclude on conflicts)
    #[arg(long, value_delimiter = ',')]
    include: Vec<String>,
    /// Comma-separated glob patterns; matching names/paths are dropped
    /// from searches, unless also matched by --include
    #[arg(long, value_delimiter = ',')]
    exclude: Vec<String>,
    /// Overrides the per-layer result limit (default: 50 per layer)
    #[arg(long = "max-results")]
    max_results: Option<u64>,
    /// Overrides the default Resident model directory (multilingual-e5-small)
    #[arg(long, value_name = "DIR")]
    resident_model: Option<PathBuf>,
    /// Shared query precision preference, from 0 (fastest) to 255 (most precise)
    #[arg(long)]
    precision: Option<u8>,
}
impl Cli {
    fn resident_layer(&self) -> Result<ResidentLayer> {
        match &self.resident_model {
            Some(model) => {
                Ok(
                    ResidentLayer::for_model(
                        absolute(model).context("resolving --resident-model")?,
                    ),
                )
            }
            None => Ok(ResidentLayer::default()),
        }
    }
}
fn parse_query(args: &[String], json_query: Option<&str>) -> Result<Query> {
    let mut fields = Map::new();
    if let Some(j) = json_query {
        if let Object(m) = from_str(j)? {
            fields.extend(m);
        }
    }
    for item in args {
        let (key, value) = item
            .split_once('=')
            .ok_or_else(|| {
                anyhow!("Invalid Query-Field (exspected key=value): {item}")
            })?;
        fields.insert(key.to_string(), JsonString(value.to_string()));
    }
    Ok(Query::from_fields(fields))
}
fn build_default_registry(resident: ResidentLayer) -> LayerRegistry {
    let mut registry = LayerRegistry::new();
    registry.register(Arc::new(GlobLayer::new())).expect("failed to register GlobLayer");
    registry.register(Arc::new(GrepLayer::new())).expect("failed to register GrepLayer");
    registry
        .register(Arc::new(TrigramLayer::new()))
        .expect("failed to register TrigramLayer");
    registry.register(Arc::new(resident)).expect("failed to register ResidentLayer");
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
/// Recursively rewrites `Lines` objects so their (numeric) string keys
/// become real YAML integers, yielding `1: text` instead of `'1': text`.
fn numeric_keys_for_lines(value: &mut YamlValue) {
    match value {
        Sequence(items) => {
            for item in items {
                numeric_keys_for_lines(item);
            }
        }
        Mapping(map) => {
            for (key, val) in map.iter_mut() {
                if key.as_str() == Some("Lines") {
                    if let Mapping(lines) = val {
                        let mut entries: Vec<(i64, YamlValue, YamlValue)> = lines
                            .iter()
                            .filter_map(|(k, v)| {
                                let n = k.as_str()?.parse::<i64>().ok()?;
                                Some((n, YamlValue::from(n), v.clone()))
                            })
                            .collect();
                        entries.sort_by_key(|(n, _, _)| *n);
                        *lines = entries.into_iter().map(|(_, k, v)| (k, v)).collect();
                    }
                } else {
                    numeric_keys_for_lines(val);
                }
            }
        }
        _ => {}
    }
}
#[tokio::main]
async fn main() -> Result<()> {
    println!("{}", run(Cli::parse()). await ?);
    Ok(())
}
async fn run(cli: Cli) -> Result<String> {
    let mode = ExecutionMode::parse(&cli.mode)
        .ok_or_else(|| anyhow!("Invalid mode: {}", cli.mode))?;
    let mut query = parse_query(&cli.query, cli.json_query.as_deref())?;
    if let Some(max_results) = cli.max_results {
        query.set("maxResults", json!(max_results));
    }
    if let Some(precision) = cli.precision {
        query.set("precision", json!(precision));
    }
    query.precision()?;
    let registry = build_default_registry(cli.resident_layer()?);
    let persistence = PersistenceManager::new(cli.root.as_deref().map(Path::new))?;
    query.set_document_root(persistence.root.clone());
    let filter = PathFilter::new(&cli.include, &cli.exclude)
        .map_err(|e| anyhow!("Invalid --include/--exclude pattern: {}", e))?;
    configure_global_filter(persistence.root.clone(), filter);
    let mut engine = Engine::new(registry, persistence, mode);
    engine.start_background();
    let result = engine.run_query(query).await;
    engine.shutdown(result.is_err()).await;
    spawn_blocking(move || drop(engine)).await?;
    let (result_set, statuses) = result?;
    let results: Vec<Value> = result_set
        .entries()
        .iter()
        .map(|e| Object(e.to_dict()))
        .collect();
    let layers: Vec<Value> = statuses.iter().map(status_to_json).collect();
    let output = json!({ "results" : results, "layers" : layers });
    let mut yaml_value = to_value(&output)?;
    numeric_keys_for_lines(&mut yaml_value);
    Ok(to_yaml_string(&yaml_value)?.trim_end().to_owned())
}
#[cfg(test)]
#[path = "test/xyrag.rs"]
mod tests;
