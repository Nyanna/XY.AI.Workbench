use crate::a::embedding_mode::EmbeddingMode;
use crate::c::task_result::TaskResult;
use crate::t::device_class::DeviceClass;
use crate::t::device_selection::DeviceSelection;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::core_config::core_config;
use crate::u::resident_core::ResidentCore;
use std::fs;

#[test]
fn embed_of_one_text_yields_a_unit_vector() {
    let config = core_config("core-embed", DeviceSelection::CpuOnly);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    let result = core.embed(vec!["Rust is a systems programming language.".into()], EmbeddingMode::Query, None);
    let Ok(TaskResult::Embeddings(rows)) = result else {
        panic!("the embedding must succeed: {result:?}");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].len(), 384);
    let norm = rows[0].iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() <= 1e-3, "norm {norm}");
    let ops = core.stats().ops;
    assert!(ops.contains(&(DeviceClass::Cpu, OpClass::Embedding, 1)), "{ops:?}");
    assert!(core.plans.plans.lock().unwrap().is_empty());
    assert!(core.shutdown().is_ok());
    let _ = fs::remove_dir_all(&config.index_dir);
}
