use std::collections::HashMap;
use std::io::Result as IoResult;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use anyhow::{anyhow, ensure, Result};
use serde::Deserialize;
use serde_json::{from_str, from_value, json, Map, Value};
use tokio::runtime::Runtime;
use crate::core::engine::ExecutionMode;
use crate::core::query::Query;
use crate::layers::dir_cache::PathFilter;
use crate::openapi::components::Error::Error;
use crate::openapi::request::query::post::json::QueryRequest::QueryRequest;
use crate::openapi::response::query::code200::json::QueryResponse::QueryResponse as QueryBody;
use crate::openapi::response::query::QueryResponse::QueryResponse;
use crate::openapi::QueryServer::QueryServer;
use crate::retrieval::{execute, prepare_query};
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
}
impl QueryServer for Server {
    fn runQuery(&self, request: QueryRequest) -> QueryResponse {
        let input = match prepare_request(request) {
            Ok(input) => input,
            Err(error) => return bad_request(&error.to_string()),
        };
        let result = self
            .runtime
            .block_on(
                execute(
                    input.query,
                    input.mode,
                    input.root.as_deref(),
                    input.resident_model.as_deref(),
                    input.filter,
                ),
            );
        let mut response = QueryResponse::new();
        match result {
            Ok(output) => response.setCode200(QueryBody::new(output)),
            Err(error) => {
                eprintln!("Query execution failed: {error:#}");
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
        if !method.eq_ignore_ascii_case("POST") || path != "/query" {
            return (
                404,
                Some("text/plain".to_owned()),
                format!("not found: {method} {path}"),
            );
        }
        let response = match from_str::<Value>(body) {
            Ok(node) if node.is_object() => self.runQuery(QueryRequest::new(node)),
            _ => bad_request("Request body must be a JSON object"),
        };
        let status = response
            .status_code()
            .and_then(|code| code.parse().ok())
            .unwrap_or(500);
        (status, response.content_type().map(str::to_owned), response.body())
    }
}
pub fn start(port: u16) -> IoResult<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    let server = Server { runtime: Runtime::new()? };
    for stream in listener.incoming() {
        server.handle_connection(stream?);
    }
    Ok(())
}
#[cfg(test)]
#[path = "test/server.rs"]
mod tests;
