use crate::a::device_class::DeviceClass;
use crate::a::device_selection::DeviceSelection;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::precision::Precision;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::task_result::TaskResult;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::core_config::core_config;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::passage_write::passage_write;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs;
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::string::ToString;
use crate::a::device_class::DeviceClass::Gpu;
use crate::a::device_selection::DeviceSelection::GpuOnly;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::c::task_result::TaskResult::Embeddings;
use crate::r::impl_resident_stats::a::op_class::OpClass::Embedding;
use crate::r::impl_resident_stats::a::op_class::OpClass::IndexWrite;
use crate::r::impl_resident_stats::a::op_class::OpClass::L2Normalization;
use crate::r::impl_resident_stats::a::op_class::OpClass::Pooling;
use crate::r::impl_resident_stats::a::op_class::OpClass::Similarity;
use crate::r::impl_resident_stats::a::op_class::OpClass::TopK;
use std::fs::remove_dir_all;

#[test]
fn gpu_only_keeps_encoder_and_scorer_off_the_cpu() {
    let config = core_config("core-gpu-only", GpuOnly);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    let (passages, request, ids) = passage_write();
    let written = core.embed(passages, Passage, Some(request));
    assert!(matches!(&written, Ok(TaskResult::EntryRefs(refs)) if *refs == ids), "{written:?}");
    let query = vec!["which programming language is built for memory safety?".to_string()];
    let Ok(Embeddings(rows)) = core.embed(query, Query, None) else {
        panic!("the query embedding must succeed");
    };
    let hits = core.similarity(rows[0].clone(), "docs", 2, Precision::default()).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].id, ids[1], "{hits:?}");
    let ops = core.stats().ops;
    let count = |device: DeviceClass, class: OpClass| {
        ops.iter()
            .filter(|(d, c, _)| *d == device && *c == class)
            .map(|(_, _, n)| *n)
            .sum::<u64>()
    };
    let gpu = Gpu(0);
    assert_eq!(count(gpu, OpClass::Embedding), 2, "{ops:?}");
    assert_eq!(count(gpu, OpClass::Similarity), 1, "{ops:?}");
    assert!(count(gpu, OpClass::IndexWrite) > 0, "{ops:?}");
    assert!(count(DeviceClass::Cpu, OpClass::Tokenization) > 0, "{ops:?}");
    let off_cpu = [
        Embedding,
        Pooling,
        L2Normalization,
        Similarity,
        TopK,
        IndexWrite,
    ];
    for class in off_cpu {
        assert_eq!(count(DeviceClass::Cpu, class), 0, "{class:?} ran on the CPU: {ops:?}");
    }
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
