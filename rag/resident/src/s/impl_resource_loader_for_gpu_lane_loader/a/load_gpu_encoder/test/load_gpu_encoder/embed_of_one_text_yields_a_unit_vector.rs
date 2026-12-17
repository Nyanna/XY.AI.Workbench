use crate::a::device_class::DeviceClass;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::h::pending_write_plan::PendingWritePlan;
use crate::a::precision::Precision;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::task_id::TaskId;
use crate::b::task_options::TaskOptions;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::core_config::core_config;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::c::task_result::TaskResult::Embeddings;
use std::convert::Into;
use std::default::Default;
use std::fs::remove_dir_all;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Mul;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn embed_of_one_text_yields_a_unit_vector() {
    let config = core_config("core-embed", CpuOnly);
    let core = ResidentCore::open(&config)
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    let result = core
        .embed(
            vec!["Rust is a systems programming language.".into()],
            Query,
            None,
            TaskOptions::default().precision,
        );
    let Ok(Embeddings(rows)) = result else {
        panic!("the embedding must succeed: {result:?}");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].len(), 384);
    let norm = rows[0].iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() <= 1e-3, "norm {norm}");
    let ops = core.stats().ops;
    assert!(ops.contains(& (DeviceClass::Cpu, OpClass::Embedding, 1)), "{ops:?}");
    assert!(core.plans.plans.lock().unwrap().is_empty());
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
