use crate::a::embedding_mode::EmbeddingMode;
use crate::a::precision::Precision;
use crate::c::task_result::TaskResult;
use crate::t::device_selection::DeviceSelection;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::core_config::core_config;
use crate::t::resident_fixtures::passage_write::passage_write;
use crate::u::resident_core::ResidentCore;
use std::fs;

#[test]
fn shutdown_saves_indexes_that_reopen_without_listing() {
    let mut config = core_config("core-reopen", DeviceSelection::CpuOnly);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    let (passages, request, ids) = passage_write();
    let written = core.embed(passages, EmbeddingMode::Passage, Some(request));
    assert!(matches!(written, Ok(TaskResult::EntryRefs(_))), "{written:?}");
    assert!(core.shutdown().is_ok());
    assert!(config.index_dir.join("docs.parquet").is_file());
    config.indexes.clear();
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("reopen failed: {e}"));
    let query = vec!["which programming language is built for memory safety?".to_string()];
    let Ok(TaskResult::Embeddings(rows)) = core.embed(query, EmbeddingMode::Query, None) else {
        panic!("the query embedding must succeed");
    };
    let hits = core.similarity(rows[0].clone(), "docs", 3, Precision::default()).unwrap();
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert_eq!(hits[0].id, ids[1], "{hits:?}");
    let ops = core.stats().ops;
    assert!(ops.iter().all(|(_, class, _)| *class != OpClass::IndexWrite), "{ops:?}");
    assert!(core.shutdown().is_ok());
    let _ = fs::remove_dir_all(&config.index_dir);
}
