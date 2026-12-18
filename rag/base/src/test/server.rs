use std::collections::HashMap;
use std::fs::write;
use std::io::ErrorKind::AddrInUse;
use std::net::{Ipv4Addr, TcpListener};
use std::thread::scope;

use serde_json::{from_str, json, Value};
use tempfile::tempdir;
use tokio::runtime::Runtime;

use crate::openapi::request::query::post::json::QueryRequest::QueryRequest;
use crate::openapi::QueryClient::QueryClient;
use crate::openapi::QueryClientImpl::QueryClientImpl;
use crate::openapi::QueryServer::QueryServer;
use super::{start, Server};

#[test]
fn query_runs_over_http_with_independent_filters() {
    let root = tempdir().unwrap();
    write(root.path().join("alpha.txt"), "needle\n").unwrap();
    write(root.path().join("beta.txt"), "needle\n").unwrap();
    let server = Server { runtime: Runtime::new().unwrap() };
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let client = QueryClientImpl::new(&format!("http://{}", listener.local_addr().unwrap()));
    let first = scope(|thread| {
        thread.spawn(|| server.handle_connection(listener.accept().unwrap().0));
        client.runQuery(QueryRequest::new(json!({
            "root": root.path(),
            "json": { "query": "no-match", "precision": 256 },
            "query": ["query=needle"],
            "mode": "sequential",
            "include": ["alpha.txt"],
            "exclude": ["alpha.txt"],
            "precision": 0,
        })))
    });
    assert_eq!(first.status_code(), Some("200"));
    assert_eq!(first.content_type(), Some("application/json"));
    let body: Value = from_str(&first.body()).unwrap();
    assert_eq!(body["results"].as_array().unwrap().len(), 1);
    assert_eq!(body["results"][0]["File"], "alpha.txt");
    assert!(body["layers"].as_array().unwrap().iter().any(|layer| layer["layer_id"] == "grep" && layer["ran"] == true));

    let second = server.runQuery(QueryRequest::new(json!({
        "root": root.path(),
        "json": { "query": "needle" },
        "exclude": ["alpha.txt"],
    })));
    assert_eq!(second.status_code(), Some("200"));
    let body: Value = from_str(&second.body()).unwrap();
    assert_eq!(body["results"].as_array().unwrap().len(), 1);
    assert_eq!(body["results"][0]["File"], "beta.txt");
}

#[test]
fn invalid_requests_return_bad_request_with_a_message() {
    let server = Server { runtime: Runtime::new().unwrap() };
    for input in [
        "{",
        "[]",
        r#"{"query":["missing-equals"]}"#,
        r#"{"query":[1]}"#,
        r#"{"json":"not an object"}"#,
        r#"{"json":{"precision":"256"}}"#,
        r#"{"mode":"invalid"}"#,
        r#"{"include":["["]}"#,
        r#"{"maxResults":-1}"#,
        r#"{"precision":256}"#,
    ] {
        let (status, content_type, body) = server.dispatch("POST", "/query", &HashMap::new(), input);
        assert_eq!(status, 400, "{input}: {body}");
        assert_eq!(content_type.as_deref(), Some("application/json"));
        let body: Value = from_str(&body).unwrap();
        assert!(body["message"].as_str().is_some_and(|s| !s.is_empty()));
    }
}

#[test]
fn execution_failure_returns_internal_server_error() {
    let root = tempdir().unwrap();
    let file = root.path().join("not-a-directory");
    write(&file, "content").unwrap();
    let server = Server { runtime: Runtime::new().unwrap() };
    let response = server.runQuery(QueryRequest::new(json!({ "root": file })));
    assert_eq!(response.status_code(), Some("500"));
    assert_eq!(response.content_type(), Some("application/json"));
    let body: Value = from_str(&response.body()).unwrap();
    assert_eq!(body["message"], "Query execution failed");
}

#[test]
fn start_reports_a_port_in_use() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    assert_eq!(start(port).unwrap_err().kind(), AddrInUse);
}
