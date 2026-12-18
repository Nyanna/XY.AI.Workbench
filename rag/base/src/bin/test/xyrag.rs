use std::fs::write;
use clap::Parser;
use serde_yaml::{from_str, Value};
use tempfile::tempdir;
use super::{run, Cli};
#[test]
fn server_mode_uses_the_default_port() {
    let cli = Cli::try_parse_from(["xyrag", "--server"]).unwrap();
    assert!(cli.server);
    assert_eq!(cli.port, 7143);
    assert!(cli.query.is_empty());
}
#[test]
fn server_port_can_be_overridden() {
    let cli = Cli::try_parse_from(["xyrag", "--server", "--port", "8080"]).unwrap();
    assert_eq!(cli.port, 8080);
    assert!(Cli::try_parse_from(["xyrag", "--server", "--port", "65536"]).is_err());
    assert!(Cli::try_parse_from(["xyrag", "--port", "8080"]).is_err());
}
fn status<'a>(output: &'a Value, id: &str) -> Option<&'a Value> {
    output["layers"]
        .as_sequence()
        .unwrap()
        .iter()
        .find(|layer| layer["layer_id"].as_str() == Some(id))
}
#[tokio::test]
async fn resident_opt_in_does_not_require_a_model_override() {
    let root = tempdir().unwrap();
    let cli = Cli::try_parse_from([
            "xyrag",
            "--root",
            root.path().to_str().unwrap(),
            "--max-results",
            "0",
            "semanticQuery=How is the cache refreshed?",
        ])
        .unwrap();
    let output: Value = from_str(&run(cli).await.unwrap()).unwrap();
    for id in ["glob", "grep", "trigram"] {
        assert!(status(& output, id).is_none());
    }
    let resident = status(&output, "resident").unwrap();
    assert_eq!(resident["ran"].as_bool(), Some(true));
    assert!(resident["detail"] ["error"].is_null());
}
#[tokio::test]
async fn precision_is_global_and_validated() {
    assert!(Cli::try_parse_from(["xyrag", "--precision", "256"]).is_err());
    assert!(Cli::try_parse_from(["xyrag", "--resident-devices", "cpu"]).is_err());
    let cli = Cli::try_parse_from(["xyrag", "--json", r#"{"precision":-1}"#]).unwrap();
    assert!(run(cli). await .unwrap_err().to_string().contains("precision"));
}
#[tokio::test]
async fn resident_model_override_does_not_activate_the_layer() {
    let root = tempdir().unwrap();
    write(root.path().join("evidence.txt"), "CaféCamel\nAdditional evidence\n")
        .unwrap();
    let root_arg = root.path().to_str().unwrap();
    let missing_model = root.path().join("missing-model");
    let model_arg = missing_model.to_str().unwrap();
    let args = [
        "xyrag",
        "--root",
        root_arg,
        "--resident-model",
        model_arg,
        "--precision",
        "64",
        "query=CaféCamel",
    ];
    let lexical = Cli::try_parse_from(args.into_iter().chain(["resident=true"]))
        .unwrap();
    let output: Value = from_str(&run(lexical).await.unwrap()).unwrap();
    for id in ["glob", "grep", "trigram"] {
        assert_eq!(status(& output, id).unwrap() ["ran"].as_bool(), Some(true));
    }
    assert!(status(& output, "resident").is_none());
    assert!(
        ! root.path().join(".xyrag/layers/resident/mirror/evidence.txt/.index.parquet")
        .exists()
    );
    let opted_in = Cli::try_parse_from(
            args
                .into_iter()
                .chain(["--json", r#"{"semanticQuery":"What evidence is available?"}"#]),
        )
        .unwrap();
    let output: Value = from_str(&run(opted_in).await.unwrap()).unwrap();
    let resident = status(&output, "resident").unwrap();
    assert_eq!(resident["stage"].as_str(), Some("generate"));
    assert_eq!(resident["contributions"].as_u64(), Some(0));
    let error = resident["detail"]["error"].as_str().unwrap();
    assert!(error.contains("opening Resident"), "{error}");
}
