use std::collections::HashMap;
use std::fs::{read_to_string, write, File};
use std::io::ErrorKind::AddrInUse;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::sync::Mutex;
use std::thread::scope;
use serde_json::{from_str, json, Value};
use tempfile::tempdir;
use super::{start, Server, ServerLog};
use crate::openapi::request::query::post::json::QueryRequest::QueryRequest;
use crate::openapi::QueryClient::QueryClient;
use crate::openapi::QueryClientImpl::QueryClientImpl;
use crate::openapi::QueryServer::QueryServer;
fn timing_fields(line: &str) -> HashMap<&str, u128> {
    line.split_whitespace()
        .filter_map(|field| field.split_once('='))
        .filter(|(key, _)| key.ends_with("_us"))
        .map(|(key, value)| (key, value.parse().unwrap()))
        .collect()
}
#[test]
fn query_runs_over_http_with_independent_filters() {
    let root = tempdir().unwrap();
    write(root.path().join("alpha.txt"), "needle\n").unwrap();
    write(root.path().join("beta.txt"), "needle\n").unwrap();
    let log_dir = tempdir().unwrap();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let (server, path) = Server::new(address, log_dir.path()).unwrap();
    let client = QueryClientImpl::new(&format!("http://{address}"));
    let first = scope(|thread| {
        thread.spawn(|| server.handle_connection(listener.accept().unwrap().0));
        client
            .runQuery(
                QueryRequest::new(
                    json!(
                        { "root" : root.path(), "json" : { "query" : "no-match",
                        "precision" : 256 }, "query" : ["query=needle"], "mode" :
                        "sequential", "include" : ["alpha.txt"], "exclude" :
                        ["alpha.txt"], "precision" : 0, }
                    ),
                ),
            )
    });
    assert_eq!(first.status_code(), Some("200"));
    assert_eq!(first.content_type(), Some("application/json"));
    let body: Value = from_str(&first.body()).unwrap();
    assert_eq!(body["results"].as_array().unwrap().len(), 1);
    assert_eq!(body["results"] [0] ["File"], "alpha.txt");
    assert!(
        body["layers"].as_array().unwrap().iter().any(| layer | layer["layer_id"] ==
        "grep" && layer["ran"] == true)
    );
    let second = server
        .runQuery(
            QueryRequest::new(
                json!(
                    { "root" : root.path(), "json" : { "query" : "needle" }, "exclude" :
                    ["alpha.txt"], }
                ),
            ),
        );
    assert_eq!(second.status_code(), Some("200"));
    let body: Value = from_str(&second.body()).unwrap();
    assert_eq!(body["results"].as_array().unwrap().len(), 1);
    assert_eq!(body["results"] [0] ["File"], "beta.txt");
    drop(server);
    assert_eq!(path.parent(), Some(log_dir.path()));
    assert_eq!(path.extension().unwrap(), "log");
    let log = read_to_string(&path).unwrap();
    let lines: Vec<_> = log.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].starts_with("timestamp_ms="));
    assert!(
        lines[0].ends_with(& format!("Listening on {address}; server log: {path:?}"))
    );
    assert!(lines[1].contains("Retrieval timings: total_us="));
    assert!(lines[2].contains("POST /query status=200 elapsed_ms="));
    let timings = timing_fields(lines[2]);
    let parts = timings["decode_us"] + timings["query_us"] + timings["encode_us"];
    assert!((parts..= parts + 2).contains(& timings["elapsed_us"]));
    assert!(! log.contains("needle"));
}
#[test]
fn one_server_keeps_trigram_state_scoped_to_each_root() {
    let first = tempdir().unwrap();
    let second = tempdir().unwrap();
    let log_dir = tempdir().unwrap();
    write(first.path().join("shared.txt"), "first-only needle\n").unwrap();
    write(second.path().join("shared.txt"), "second-only needle\n").unwrap();
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let (server, _) = Server::new(address, log_dir.path()).unwrap();
    for (root, expected) in [
        (first.path(), "first-only needle"),
        (second.path(), "second-only needle"),
        (first.path(), "first-only needle"),
    ] {
        let request = json!(
            { "root" : root, "json" : { "query" : "needle" }, "include" : ["shared.txt"]
            }
        );
        let (status, _, body) = server
            .dispatch("POST", "/query", &HashMap::new(), &request.to_string());
        assert_eq!(status, 200);
        let body: Value = from_str(&body).unwrap();
        assert_eq!(body["results"].as_array().unwrap().len(), 1);
        assert_eq!(body["results"] [0] ["Lines"] ["1"], expected);
        assert!(
            body["layers"].as_array().unwrap().iter().any(| layer | layer["layer_id"] ==
            "trigram" && layer["contributions"] == 1)
        );
    }
}
#[test]
fn invalid_requests_return_bad_request_with_a_message() {
    let log_dir = tempdir().unwrap();
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let (server, path) = Server::new(address, log_dir.path()).unwrap();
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
        let (status, content_type, body) = server
            .dispatch("POST", "/query", &HashMap::new(), input);
        assert_eq!(status, 400, "{input}: {body}");
        assert_eq!(content_type.as_deref(), Some("application/json"));
        let body: Value = from_str(&body).unwrap();
        assert!(body["message"].as_str().is_some_and(| s | ! s.is_empty()));
    }
    let (status, _, _) = server.dispatch("GET", "/arbitrary-path", &HashMap::new(), "");
    assert_eq!(status, 404);
    let log = read_to_string(path).unwrap();
    assert!(log.contains("POST /query status=400 elapsed_ms="));
    assert!(log.contains("Unmatched request status=404 elapsed_ms="));
    assert!(! log.contains("arbitrary-path"));
}
#[test]
fn execution_failure_returns_internal_server_error() {
    let root = tempdir().unwrap();
    let file = root.path().join("not-a-directory");
    write(&file, "content").unwrap();
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let (server, path) = Server::new(address, root.path()).unwrap();
    let response = server.runQuery(QueryRequest::new(json!({ "root" : file })));
    assert_eq!(response.status_code(), Some("500"));
    assert_eq!(response.content_type(), Some("application/json"));
    let body: Value = from_str(&response.body()).unwrap();
    assert_eq!(body["message"], "Query execution failed");
    assert!(read_to_string(path).unwrap().contains("Query execution failed:"));
}
#[test]
fn server_output_mirrors_the_log_bytes() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("mirror.log");
    let log = ServerLog(Mutex::new(File::create(&path).unwrap()));
    let mut mirror = Vec::new();
    log.write(format_args!("Listening"), &mut mirror).unwrap();
    log.write(format_args!("Resident: chunks_embedded_total=3"), &mut mirror).unwrap();
    let contents = read_to_string(path).unwrap();
    assert_eq!(contents.as_bytes(), mirror.as_slice());
    assert_eq!(contents.lines().count(), 2);
}
#[test]
fn http_semantic_query_records_resident_progress_before_http_status() {
    let root = tempdir().unwrap();
    write(root.path().join("document.txt"), "Example text\n").unwrap();
    let log_dir = tempdir().unwrap();
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let (server, path) = Server::new(address, log_dir.path()).unwrap();
    let request = json!(
        { "root" : root.path(), "residentModel" : root.path().join("missing-model"),
        "json" : { "semanticQuery" : "example" }, }
    );
    let (status, _, _) = server
        .dispatch("POST", "/query", &HashMap::new(), &request.to_string());
    assert_eq!(status, 200);
    let log = read_to_string(path).unwrap();
    let selected = log.find("Resident: selected files=1").unwrap();
    let failed = log.find("Resident: could not open indexer:").unwrap();
    let completed = log.find("POST /query status=200").unwrap();
    let resident = log.find("Resident timings: total_us=").unwrap();
    let retrieval = log.find("Retrieval timings: total_us=").unwrap();
    assert!(
        selected < failed && failed < resident && resident < retrieval && retrieval <
        completed
    );
    let timing_line = log[resident..].lines().next().unwrap();
    let timings = timing_fields(timing_line);
    assert_eq!(timings["search_us"], 0);
    assert_eq!(timings["original_lines_us"], 0);
    assert!(timings["total_us"] >= timings["discover_us"] + timings["open_indexer_us"]);
    assert!(timing_line.contains("indexes_unavailable=1"));
}
#[test]
fn start_reports_a_port_in_use() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    assert_eq!(start(port).unwrap_err().kind(), AddrInUse);
}
