use crate::a::device_class::DeviceClass;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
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
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::string::ToString;
#[test]
fn shutdown_saves_indexes_that_reopen_without_listing() {
    let mut config = core_config("core-reopen", CpuOnly);
    let core = ResidentCore::open(&config)
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    let (passages, request, ids) = passage_write();
    let written = core.embed(passages, Passage, Some(request), Precision::MOST_PRECISE);
    assert!(matches!(written, Ok(TaskResult::EntryRefs(_))), "{written:?}");
    assert!(core.shutdown().is_ok());
    assert!(config.index_dir.join("docs.parquet").is_file());
    config.indexes.clear();
    let core = ResidentCore::open(&config)
        .unwrap_or_else(|e| panic!("reopen failed: {e}"));
    let query = vec![
        "which programming language is built for memory safety?".to_string()
    ];
    let Ok(Embeddings(rows)) = core.embed(query, Query, None, Precision::MOST_PRECISE)
    else {
        panic!("the query embedding must succeed");
    };
    let hits = core
        .similarity(rows[0].clone(), "docs", 3, Precision::MOST_PRECISE)
        .unwrap();
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert_eq!(hits[0].id, ids[1], "{hits:?}");
    let ops = core.stats().ops;
    assert!(ops.iter().all(| (_, class, _) | * class != OpClass::IndexWrite), "{ops:?}");
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
