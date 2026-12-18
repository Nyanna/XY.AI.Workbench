use std::fs::{create_dir, metadata, read, write};
use std::path::Path;
use std::process::Command;

use serde_yaml::{from_slice, Value};
use tempfile::tempdir;

fn semantic_query(root: &Path) -> Value {
    let model =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../resident/model/multilingual-e5-small");
    let output = Command::new(env!("CARGO_BIN_EXE_xyrag"))
        .arg("--root")
        .arg(root)
        .arg("--resident-model")
        .arg(model)
        .args([
            "--mode",
            "sequential",
            "--max-results",
            "1",
            "semanticQuery=Mango als tropische Frucht",
        ])
        .env("RAYON_NUM_THREADS", "2")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    from_slice(&output.stdout).unwrap()
}

#[test]
#[ignore = "requires CUDA and the local multilingual-e5-small model"]
fn dual_cli_semantic_smoke_reuses_indexes_after_process_restart() {
    let root = tempdir().unwrap();
    create_dir(root.path().join("fruit")).unwrap();
    create_dir(root.path().join("engine")).unwrap();
    write(
        root.path().join("fruit/mango.txt"),
        "CaféCamel und Straße\r\n\r\nDie tropische Frucht Mango",
    )
    .unwrap();
    write(
        root.path().join("engine/motor.txt"),
        "The crankshaft is made of steel.\n",
    )
    .unwrap();
    let mirror = root.path().join(".xyrag/layers/resident/mirror");
    let paths = ["fruit/mango.txt", "engine/motor.txt"]
        .map(|name| mirror.join(name).join(".index.parquet"));
    let snapshot = || {
        paths.each_ref().map(|path| {
            (
                metadata(path).unwrap().modified().unwrap(),
                read(path).unwrap(),
            )
        })
    };
    let verify = |output: &Value, refreshed: u64| {
        let layer = output["layers"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|layer| layer["layer_id"].as_str() == Some("resident"))
            .unwrap();
        let detail = &layer["detail"];
        assert_eq!(detail["indexes_used"].as_u64(), Some(2), "{detail:?}");
        assert_eq!(
            detail["indexes_unavailable"].as_u64(),
            Some(0),
            "{detail:?}"
        );
        assert_eq!(detail["indexes_refreshed"].as_u64(), Some(refreshed));
        let results = output["results"].as_sequence().unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0]["File"].as_str(), Some("fruit/mango.txt"));
        let lines = results[0]["Lines"].as_mapping().unwrap();
        assert_eq!(
            lines[&Value::from(1)].as_str(),
            Some("CaféCamel und Straße")
        );
        assert_eq!(lines[&Value::from(2)].as_str(), Some(""));
        assert_eq!(
            lines[&Value::from(3)].as_str(),
            Some("Die tropische Frucht Mango")
        );
    };
    verify(&semantic_query(root.path()), 2);
    let before = snapshot();
    verify(&semantic_query(root.path()), 0);
    assert_eq!(snapshot(), before);
}
