use crate::a::embedding_mode::EmbeddingMode;
use crate::a::precision::Precision;
use crate::c::task_result::TaskResult;
use crate::t::device_class::DeviceClass;
use crate::t::device_selection::DeviceSelection;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::core_config::core_config;
use crate::t::resident_fixtures::passage_write::passage_write;
use crate::u::resident_core::ResidentCore;
use std::fs;

#[test]
fn gpu_only_keeps_encoder_and_scorer_off_the_cpu() {
    let config = core_config("core-gpu-only", DeviceSelection::GpuOnly);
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
    let ops = core.stats().ops;
    let count = |device: DeviceClass, class: OpClass| {
        ops.iter()
            .filter(|(d, c, _)| *d == device && *c == class)
            .map(|(_, _, n)| *n)
            .sum::<u64>()
    };
    let gpu = DeviceClass::Gpu(0);
    assert_eq!(count(gpu, OpClass::Embedding), 2, "{ops:?}");
    assert_eq!(count(gpu, OpClass::Similarity), 1, "{ops:?}");
    assert!(count(gpu, OpClass::IndexWrite) > 0, "{ops:?}");
    assert!(count(DeviceClass::Cpu, OpClass::Tokenization) > 0, "{ops:?}");
    let off_cpu = [
        OpClass::Embedding,
        OpClass::Pooling,
        OpClass::L2Normalization,
        OpClass::Similarity,
        OpClass::TopK,
        OpClass::IndexWrite,
    ];
    for class in off_cpu {
        assert_eq!(count(DeviceClass::Cpu, class), 0, "{class:?} ran on the CPU: {ops:?}");
    }
    assert!(core.shutdown().is_ok());
    let _ = fs::remove_dir_all(&config.index_dir);
}
