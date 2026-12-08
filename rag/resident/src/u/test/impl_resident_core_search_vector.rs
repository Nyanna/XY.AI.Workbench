use crate::a::embedding_mode::EmbeddingMode;
use crate::a::precision::Precision;
use crate::c::task_result::TaskResult;
use crate::t::device_selection::DeviceSelection;
use crate::t::resident_error::ResidentError;
use crate::t::resident_fixtures::core_config::core_config;
use crate::t::resident_fixtures::passage_write::passage_write;
use crate::u::resident_core::ResidentCore;
use std::fs;

#[test]
fn embeds_a_unit_query_vector_and_returns_ranked_hits_up_to_the_limit() {
    let config = core_config("search-vector", DeviceSelection::CpuOnly);
    let core = ResidentCore::open(&config).unwrap();
    let (passages, request, ids) = passage_write();
    let written = core.embed(passages, EmbeddingMode::Passage, Some(request)).unwrap();
    assert!(matches!(written, TaskResult::EntryRefs(refs) if refs == ids));

    let query = "which programming language is built for memory safety?";
    let vector = core.embed_query(query).unwrap();
    assert_eq!(vector.len(), core.dimension);
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() <= 1e-3, "norm {norm}");

    let hits = core.search_vector(query, "docs", 2, Precision::default()).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, ids[1]);
    assert!(hits[0].score > hits[1].score);
    let top = core.search_vector(query, "docs", 1, Precision::default()).unwrap();
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].id, hits[0].id);

    core.shutdown().unwrap();
    let _ = fs::remove_dir_all(&config.index_dir);
}

#[test]
fn validates_inputs_and_does_not_run_tasks_for_zero_top_k() {
    let config = core_config("search-validation", DeviceSelection::CpuOnly);
    let core = ResidentCore::open(&config).unwrap();
    let before = core.stats();
    let precision = Precision::default();
    assert!(matches!(core.search_vector(" \n", "docs", 1, precision), Err(ResidentError::Config(_))));
    assert!(matches!(core.search_vector("Rust", "missing", 0, precision), Err(ResidentError::Config(_))));
    assert!(core.search_vector("Rust", "docs", 0, precision).unwrap().is_empty());
    assert_eq!(core.stats(), before);

    core.shutdown().unwrap();
    let _ = fs::remove_dir_all(&config.index_dir);
}
