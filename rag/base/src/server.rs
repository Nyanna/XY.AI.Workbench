use std::collections::HashMap;
use std::env::temp_dir;
use std::fmt::Arguments;
use std::fs::File;
use std::io::{stdout, Error as IoError, Result as IoResult, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use anyhow::{anyhow, ensure, Result};
use serde::Deserialize;
use serde_json::{from_str, from_value, json, Map, Value};
use tempfile::Builder;
use tokio::runtime::Runtime;
use crate::core::engine::ExecutionMode;
use crate::core::query::Query;
use crate::layers::dir_cache::PathFilter;
use crate::openapi::components::Error::Error;
use crate::openapi::request::query::post::json::QueryRequest::QueryRequest;
use crate::openapi::response::query::code200::json::QueryResponse::QueryResponse as QueryBody;
use crate::openapi::response::query::QueryResponse::QueryResponse;
use crate::openapi::QueryServer::QueryServer;
use crate::retrieval::{prepare_query, Retrieval};
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct QueryInput {
    query: Vec<String>,
    json: Option<Map<String, Value>>,
    root: Option<PathBuf>,
    mode: Option<String>,
    include: Vec<String>,
    exclude: Vec<String>,
    max_results: Option<u64>,
    resident_model: Option<PathBuf>,
    precision: Option<u8>,
}
struct PreparedQuery {
    query: Query,
    mode: ExecutionMode,
    root: Option<PathBuf>,
    resident_model: Option<PathBuf>,
    filter: PathFilter,
}
fn prepare_request(request: QueryRequest) -> Result<PreparedQuery> {
    let body = request.into_node();
    ensure!(body.is_object(), "Request body must be a JSON object");
    let input: QueryInput = from_value(body)?;
    let mode = input.mode.as_deref().unwrap_or("parallel");
    let mode = ExecutionMode::parse(mode)
        .ok_or_else(|| anyhow!("Invalid mode: {mode}"))?;
    let query = prepare_query(
        &input.query,
        input.json.unwrap_or_default(),
        input.max_results,
        input.precision,
    )?;
    ensure!(
        query.get("maxResults").is_none() || query.get_usize("maxResults").is_some(),
        "maxResults must be a non-negative integer"
    );
    for field in ["query", "semanticQuery", "directory"] {
        ensure!(
            query.get(field).is_none() || query.get_str(field).is_some(),
            "{field} must be a string"
        );
    }
    let filter = PathFilter::new(&input.include, &input.exclude)
        .map_err(|e| anyhow!("Invalid include/exclude pattern: {e}"))?;
    Ok(PreparedQuery {
        query,
        mode,
        root: input.root,
        resident_model: input.resident_model,
        filter,
    })
}
fn bad_request(message: &str) -> QueryResponse {
    let mut response = QueryResponse::new();
    response.setCode400(Error::new(json!({ "message" : message })));
    response
}
struct Server {
    runtime: Runtime,
    retrieval: Retrieval,
    log: Arc<ServerLog>,
}
impl Server {
    fn new(address: SocketAddr, log_dir: &Path) -> IoResult<(Self, PathBuf)> {
        let runtime = Runtime::new()?;
        let (log, path) = Builder::new()
            .prefix("xyrag-server-")
            .suffix(".log")
            .tempfile_in(log_dir)
            .map_err(|error| {
                IoError::new(
                    error.kind(),
                    format!(
                        "Could not create server log in {}: {error}", log_dir.display()
                    ),
                )
            })?
            .keep()?;
        let log = Arc::new(ServerLog(Mutex::new(log)));
        log.write(
            format_args!("Listening on {address}; server log: {path:?}"),
            stdout(),
        )?;
        Ok((
            Self {
                runtime,
                retrieval: Retrieval::new(),
                log,
            },
            path,
        ))
    }
}
struct ServerLog(Mutex<File>);
impl ServerLog {
    fn record(&self, message: Arguments<'_>) {
        if let Err(error) = self.write(message, stdout()) {
            eprintln!("Could not write to server log: {error}");
        }
    }
    fn write(&self, message: Arguments<'_>, mut mirror: impl Write) -> IoResult<()> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let line = format!("timestamp_ms={timestamp} {message}\n");
        let mut file = self
            .0
            .lock()
            .map_err(|_| IoError::other("Server log lock poisoned"))?;
        file.write_all(line.as_bytes())?;
        let _ = mirror.write_all(line.as_bytes()).and_then(|_| mirror.flush());
        Ok(())
    }
}
impl QueryServer for Server {
    fn runQuery(&self, request: QueryRequest) -> QueryResponse {
        let input = match prepare_request(request) {
            Ok(input) => input,
            Err(error) => return bad_request(&error.to_string()),
        };
        let log = Arc::clone(&self.log);
        let progress = Arc::new(move |message: Arguments<'_>| log.record(message));
        let result = self
            .runtime
            .block_on(
                self
                    .retrieval
                    .execute_with_progress(
                        input.query,
                        input.mode,
                        input.root.as_deref(),
                        input.resident_model.as_deref(),
                        input.filter,
                        Some(progress),
                    ),
            );
        let mut response = QueryResponse::new();
        match result {
            Ok(output) => response.setCode200(QueryBody::new(output)),
            Err(error) => {
                self.log.record(format_args!("Query execution failed: {error:#}"));
                response
                    .setCode500(
                        Error::new(json!({ "message" : "Query execution failed" })),
                    );
            }
        }
        response
    }
    fn dispatch(
        &self,
        method: &str,
        path: &str,
        _query_params: &HashMap<String, String>,
        body: &str,
    ) -> (u16, Option<String>, String) {
        let started = Instant::now();
        if !method.eq_ignore_ascii_case("POST") || path != "/query" {
            let result = (
                404,
                Some("text/plain".to_owned()),
                format!("not found: {method} {path}"),
            );
            self.log
                .record(
                    format_args!(
                        "Unmatched request status={} elapsed_ms={}", result.0, started
                        .elapsed().as_millis()
                    ),
                );
            return result;
        }
        let decoded = from_str::<Value>(body);
        let query_started = Instant::now();
        let response = match decoded {
            Ok(node) if node.is_object() => self.runQuery(QueryRequest::new(node)),
            _ => bad_request("Request body must be a JSON object"),
        };
        let encode_started = Instant::now();
        let status = response
            .status_code()
            .and_then(|code| code.parse().ok())
            .unwrap_or(500);
        let result = (
            status,
            response.content_type().map(str::to_owned),
            response.body(),
        );
        let finished = Instant::now();
        let elapsed = finished.duration_since(started);
        self.log
            .record(
                format_args!(
                    "POST /query status={status} elapsed_ms={} elapsed_us={} decode_us={} query_us={} encode_us={}",
                    elapsed.as_millis(), elapsed.as_micros(), query_started
                    .duration_since(started).as_micros(), encode_started
                    .duration_since(query_started).as_micros(), finished
                    .duration_since(encode_started).as_micros()
                ),
            );
        result
    }
}
pub fn start(port: u16) -> IoResult<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    let (server, _) = Server::new(listener.local_addr()?, &temp_dir())?;
    for stream in listener.incoming() {
        server.handle_connection(stream?);
    }
    Ok(())
}
#[cfg(test)]
#[path = "test/server.rs"]
mod tests;
