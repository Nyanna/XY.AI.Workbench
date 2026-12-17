use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::precision::Precision;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::task_result::TaskResult;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::core_config::core_config;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::passage_write::passage_write;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::c::task_result::TaskResult::Embeddings;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs::remove_dir_all;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::string::ToString;
#[test]
fn embedded_passages_are_found_by_similarity() {
    let config = core_config("core-similarity", CpuOnly);
    let core = ResidentCore::open(&config)
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    let (passages, request, ids) = passage_write();
    let written = core.embed(passages, Passage, Some(request), Precision::MOST_PRECISE);
    assert!(
        matches!(& written, Ok(TaskResult::EntryRefs(refs)) if * refs == ids),
        "{written:?}"
    );
    let query = vec![
        "which programming language is built for memory safety?".to_string()
    ];
    let Ok(Embeddings(rows)) = core.embed(query, Query, None, Precision::MOST_PRECISE)
    else {
        panic!("the query embedding must succeed");
    };
    let hits = core
        .similarity(rows[0].clone(), "docs", 2, Precision::MOST_PRECISE)
        .unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, ids[1], "{hits:?}");
    assert!(hits[0].score > hits[1].score, "{hits:?}");
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
