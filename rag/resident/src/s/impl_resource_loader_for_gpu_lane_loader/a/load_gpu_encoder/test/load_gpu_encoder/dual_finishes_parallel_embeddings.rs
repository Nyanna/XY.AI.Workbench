use crate::a::device_class::DeviceClass;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::precision::Precision;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::b::task_options::TaskOptions;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::core_config::core_config;
use crate::a::device_selection::DeviceSelection::Dual;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::r::impl_resident_stats::a::op_class::OpClass::Embedding;
use crate::c::task_result::TaskResult::Embeddings;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs::remove_dir_all;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Barrier;
use std::thread::scope;
use std::vec::Vec;

#[test]
fn dual_finishes_parallel_embeddings() {
    let config = core_config("core-dual", Dual);
    let core = ResidentCore::open(&config)
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    const TASKS: usize = 4;
    let start = Barrier::new(TASKS);
    let results: Vec<_> = scope(|s| {
        let handles: Vec<_> = (0..TASKS)
            .map(|i| {
                let core = &core;
                let start = &start;
                s.spawn(move || {
                    let text = format!("Topic {i}.");
                    start.wait();
                    core.embed(
                        vec![text],
                        Passage,
                        None,
                        TaskOptions::default().precision,
                    )
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for result in &results {
        match result {
            Ok(Embeddings(rows)) => {
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].len(), 384);
            }
            other => panic!("every embedding must succeed: {other:?}"),
        }
    }
    let ops = core.stats().ops;
    let per_device: Vec<(DeviceClass, u64)> = ops
        .iter()
        .filter(|(_, class, _)| *class == Embedding)
        .map(|(device, _, n)| (*device, *n))
        .collect();
    let total: u64 = per_device.iter().map(|(_, n)| *n).sum();
    assert_eq!(total, TASKS as u64, "one embedding operation per task: {ops:?}");
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
