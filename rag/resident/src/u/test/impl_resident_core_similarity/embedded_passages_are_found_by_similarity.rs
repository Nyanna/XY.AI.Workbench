use crate::a::embedding_mode::EmbeddingMode;
use crate::a::precision::Precision;
use crate::c::task_result::TaskResult;
use crate::t::device_selection::DeviceSelection;
use crate::t::resident_fixtures::core_config::core_config;
use crate::t::resident_fixtures::passage_write::passage_write;
use crate::u::resident_core::ResidentCore;
use std::fs;

#[test]
fn embedded_passages_are_found_by_similarity() {
    let config = core_config("core-similarity", DeviceSelection::CpuOnly);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    let (passages, request, ids) = passage_write();
    let written = core.embed(passages, EmbeddingMode::Passage, Some(request));
    assert!(matches!(&written, Ok(TaskResult::EntryRefs(refs)) if *refs == ids), "{written:?}");
    let query = vec!["which programming language is built for memory safety?".to_string()];
    let Ok(TaskResult::Embeddings(rows)) = core.embed(query, EmbeddingMode::Query, None) else {
        panic!("the query embedding must succeed");
    };
    let hits = core.similarity(rows[0].clone(), "docs", 2, Precision::default()).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, ids[1], "{hits:?}");
    assert!(hits[0].score > hits[1].score, "{hits:?}");
    assert!(core.shutdown().is_ok());
    let _ = fs::remove_dir_all(&config.index_dir);
}
