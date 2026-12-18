//! CLI entry point of the xy.ai.rag engine.
use std::path::{Path, PathBuf};
use anyhow::{anyhow, Context, Result};
use clap::Parser;
use serde_json::Value::Object;
use serde_json::{from_str, Map};
use serde_yaml::Value::{Mapping, Sequence};
use serde_yaml::{to_string as to_yaml_string, to_value, Value as YamlValue};
use tokio::runtime::Runtime;
use xy_ai_rag::core::engine::ExecutionMode;
use xy_ai_rag::layers::dir_cache::PathFilter;
use xy_ai_rag::retrieval::{execute, prepare_query};
use xy_ai_rag::server::start as start_server;
#[derive(Parser, Debug)]
#[command(name = "xyrag", about = "xy.ai.rag - Layered Anytime Retrieval Engine")]
struct Cli {
    /// Start the local HTTP server instead of running a CLI query
    #[arg(long)]
    server: bool,
    /// HTTP server port
    #[arg(long, requires = "server", default_value_t = 7143)]
    port: u16,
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
fn main() -> Result<()> {
    let cli = Cli::parse();
    if cli.server {
        return start_server(cli.port)
            .with_context(|| format!("Serving HTTP on port {}", cli.port));
    }
    println!("{}", Runtime::new() ?.block_on(run(cli)) ?);
    Ok(())
}
async fn run(cli: Cli) -> Result<String> {
    let mode = ExecutionMode::parse(&cli.mode)
        .ok_or_else(|| anyhow!("Invalid mode: {}", cli.mode))?;
    let mut fields = Map::new();
    if let Some(json_query) = cli.json_query.as_deref() {
        if let Object(values) = from_str(json_query)? {
            fields = values;
        }
    }
    let query = prepare_query(&cli.query, fields, cli.max_results, cli.precision)?;
    let filter = PathFilter::new(&cli.include, &cli.exclude)
        .map_err(|e| anyhow!("Invalid --include/--exclude pattern: {e}"))?;
    let output = execute(
            query,
            mode,
            cli.root.as_deref().map(Path::new),
            cli.resident_model.as_deref(),
            filter,
        )
        .await?;
    let mut yaml_value = to_value(&output)?;
    numeric_keys_for_lines(&mut yaml_value);
    Ok(to_yaml_string(&yaml_value)?.trim_end().to_owned())
}
#[cfg(test)]
#[path = "test/xyrag.rs"]
mod tests;
