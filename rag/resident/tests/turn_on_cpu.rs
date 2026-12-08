use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use xy_ai_rag::{DeviceSelection, Precision, Resident, ResidentConfig};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("resident-cpu-{}-{stamp}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn searches_indexed_sources_before_and_after_reopen() {
    let scratch = Scratch::new();
    let root = scratch.0.join("sources");
    fs::create_dir_all(root.join("nested")).unwrap();
    let source = root.join("nested/rust.txt");
    let text = "Rust is a systems programming language.\nIts ownership model ensures memory safety without garbage collection.\n";
    fs::write(&source, text).unwrap();
    fs::write(root.join("cats.txt"), "Cats enjoy chasing toys and sleeping in sunny rooms.\n").unwrap();

    let model = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let mut config = ResidentConfig::new(model, scratch.0.join("index"));
    config.devices = DeviceSelection::CpuOnly;
    config.workers = Some(2);
    config.indexes.push("docs".to_owned());
    let precision = Precision::default();
    let query = "Which programming language guarantees memory safety with ownership?";
    let resident = Resident::open(config.clone()).unwrap();
    let report = resident.index_tree("docs", &root).unwrap();
    assert_eq!(report.entries_written, 2);

    let hits = resident.search("docs", query, 2, precision).unwrap();
    assert_eq!(hits.len(), 2);
    assert!(hits[0].score > hits[1].score);
    assert_eq!(hits[0].path, source);
    assert_eq!(hits[0].byte_range, 0..text.len() as u64);
    assert_eq!(hits[0].line_range, 1..3);
    assert_eq!(hits[0].snippet, text);
    assert!(!hits[0].stale);
    assert_eq!(resident.discarded_search_hits(), 0);
    resident.save("docs").unwrap();
    drop(resident);

    let reopened = Resident::open(config).unwrap();
    assert_eq!(reopened.search("docs", query, 2, precision).unwrap(), hits);
    fs::write(&source, "The indexed text has been replaced.\n").unwrap();
    let changed = reopened.search("docs", query, 1, precision).unwrap();
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].path, source);
    assert!(changed[0].stale);
    assert!(changed[0].snippet.is_empty());
}
