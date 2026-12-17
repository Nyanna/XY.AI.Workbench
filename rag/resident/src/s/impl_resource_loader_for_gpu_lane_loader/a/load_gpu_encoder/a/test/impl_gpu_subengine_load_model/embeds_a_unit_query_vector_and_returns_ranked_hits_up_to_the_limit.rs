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
use std::cmp::PartialEq;
use std::default::Default;
use std::fs::remove_dir_all;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Mul;
use std::option::Option::Some;
#[test]
fn embeds_a_unit_query_vector_and_returns_ranked_hits_up_to_the_limit() {
    let config = core_config("search-vector", CpuOnly);
    let core = ResidentCore::open(&config).unwrap();
    let (passages, request, ids) = passage_write();
    let written = core
        .embed(passages, Passage, Some(request), Precision::MOST_PRECISE)
        .unwrap();
    assert!(matches!(written, TaskResult::EntryRefs(refs) if refs == ids));
    let query = "which programming language is built for memory safety?";
    let vector = core.embed_query(query, Precision::MOST_PRECISE).unwrap();
    assert_eq!(vector.len(), core.dimension);
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() <= 1e-3, "norm {norm}");
    let hits = core.search_vector(query, "docs", 2, Precision::MOST_PRECISE).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, ids[1]);
    assert!(hits[0].score > hits[1].score);
    let top = core.search_vector(query, "docs", 1, Precision::MOST_PRECISE).unwrap();
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].id, hits[0].id);
    core.shutdown().unwrap();
    let _ = remove_dir_all(&config.index_dir);
}
