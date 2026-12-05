use crate::a::embedding_mode::EmbeddingMode;
use crate::c::task_result::TaskResult;
use crate::t::device_class::DeviceClass;
use crate::t::device_selection::DeviceSelection;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::core_config::core_config;
use crate::u::resident_core::ResidentCore;
use std::fs;
use std::thread;

#[test]
fn dual_finishes_parallel_embeddings() {
    let config = core_config("core-dual", DeviceSelection::Dual);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    let results: Vec<_> = thread::scope(|s| {
        let handles: Vec<_> = (0..32)
            .map(|i| {
                let core = &core;
                s.spawn(move || {
                    let text = format!("Passage number {i} talks about topic {}.", i * 7);
                    core.embed(vec![text], EmbeddingMode::Passage, None)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for result in &results {
        match result {
            Ok(TaskResult::Embeddings(rows)) => {
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].len(), 384);
            }
            other => panic!("every embedding must succeed: {other:?}"),
        }
    }
    let ops = core.stats().ops;
    let per_device: Vec<(DeviceClass, u64)> = ops
        .iter()
        .filter(|(_, class, _)| *class == OpClass::Embedding)
        .map(|(device, _, n)| (*device, *n))
        .collect();
    println!("embedding operations per device: {per_device:?}");
    let total: u64 = per_device.iter().map(|(_, n)| *n).sum();
    assert_eq!(total, 32, "one embedding operation per task: {ops:?}");
    assert!(core.shutdown().is_ok());
    let _ = fs::remove_dir_all(&config.index_dir);
}
