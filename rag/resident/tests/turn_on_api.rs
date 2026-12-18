//! External contract of the resident facade.
use std::error::Error;
use std::ops::Range;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use xy_ai_resident::ChunkingConfig;
use xy_ai_resident::DeviceClass;
use xy_ai_resident::DeviceSelection;
use xy_ai_resident::DeviceStats;
use xy_ai_resident::IndexReport;
use xy_ai_resident::OpClass;
use xy_ai_resident::Precision;
use xy_ai_resident::Resident;
use xy_ai_resident::ResidentConfig;
use xy_ai_resident::ResidentError;
use xy_ai_resident::SearchHit;
use xy_ai_resident::TreeFilter;
use std::env::temp_dir;
use xy_ai_resident::DeviceSelection::CpuOnly;
use xy_ai_resident::DeviceSelection::Dual;
use xy_ai_resident::DeviceSelection::GpuOnly;
use xy_ai_resident::ResidentError::Model;
use xy_ai_resident::ResidentError::ShutDown;
use xy_ai_resident::TaskOptions;
#[test]
fn all_public_types_are_reachable() {
    let report = IndexReport {
        files_seen: 2,
        files_indexed: 1,
        files_skipped: 1,
        chunks: 3,
        entries_written: 3,
        elapsed: Duration::from_millis(5),
    };
    assert_eq!(IndexReport::default().files_seen, 0);
    assert_eq!(report.chunks, 3);
    let hit = SearchHit {
        path: PathBuf::from("src/lib.rs"),
        byte_range: Range { start: 0, end: 10 },
        line_range: Range { start: 1, end: 2 },
        chunk: 0,
        score: 0.9,
        stale: false,
        snippet: "fn main".to_string(),
    };
    assert_eq!(hit.clone(), hit);
    let stats = DeviceStats {
        ops: vec![(DeviceClass::Gpu(0), OpClass::Embedding, 4)],
    };
    assert_eq!(stats.ops.len(), 1);
    assert!(DeviceStats::default().ops.is_empty());
    let chunking = ChunkingConfig {
        max_tokens: 128,
        overlap_tokens: 16,
    };
    assert_eq!(chunking.overlap_tokens, 16);
    for selection in [CpuOnly, GpuOnly, Dual] {
        let mut config = ResidentConfig::new("m", "i");
        config.devices = selection;
        assert_eq!(config.devices, selection);
    }
}
#[test]
fn precision_is_a_level_between_fastest_and_most_precise() {
    assert_eq!(Precision::FASTEST.level(), 0);
    assert_eq!(Precision::MOST_PRECISE.level(), u8::MAX);
    assert_eq!(TaskOptions::default().precision, Precision::FASTEST);
    assert_eq!(Precision::new(42).level(), 42);
    assert!(Precision::FASTEST < Precision::new(1));
}
#[test]
fn search_takes_a_precision_wish() {
    let search: fn(
        &Resident,
        &str,
        &str,
        usize,
        TaskOptions,
    ) -> Result<Vec<SearchHit>, ResidentError> = Resident::search;
    let index_tree: fn(
        &Resident,
        &str,
        &Path,
        TaskOptions,
    ) -> Result<IndexReport, ResidentError> = Resident::index_tree;
    let _ = (search, index_tree);
}
#[test]
fn resident_config_new_has_sensible_defaults() {
    let config = ResidentConfig::new("model/multilingual-e5-small", ".bin/index");
    assert_eq!(config.model_dir, Path::new("model/multilingual-e5-small"));
    assert_eq!(config.index_dir, Path::new(".bin/index"));
    assert_eq!(config.devices, DeviceSelection::Dual);
    assert_eq!(config.workers, None);
    assert!(config.indexes.is_empty());
    assert!(config.chunking.max_tokens > config.chunking.overlap_tokens);
    assert_eq!(config.filter, TreeFilter::default());
    for dir in [".git", "target", ".bin", "node_modules"] {
        assert!(config.filter.skip_dirs.iter().any(| d | d == dir), "missing {dir}");
    }
    assert!(config.filter.extensions.iter().any(| e | e == "rs"));
    assert!(! config.filter.follow_symlinks);
}
#[test]
fn resident_error_is_a_std_error() {
    let error: Box<dyn Error + Send + Sync> = Box::new(ShutDown);
    assert!(! error.to_string().is_empty());
}
#[test]
fn resident_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Resident>();
}
#[test]
fn open_with_missing_model_dir_fails() {
    let config = ResidentConfig::new(
        "/nonexistent/model",
        temp_dir().join("resident-index"),
    );
    match Resident::open(config) {
        Err(Model(text)) => assert!(text.contains("/nonexistent/model"), "{text}"),
        Err(other) => panic!("unexpected error: {other}"),
        Ok(_) => panic!("open must fail"),
    }
}
