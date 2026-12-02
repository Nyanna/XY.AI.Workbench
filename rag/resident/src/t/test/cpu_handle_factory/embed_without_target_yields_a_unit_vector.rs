use crate::a::task_params::TaskParams;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::cpu_handle_factory::tests::cpu_engine::cpu_engine;
use crate::t::cpu_handle_factory::tests::wait_output::wait_output;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::embed_task::embed_task;
use std::fs;
#[test]
fn embed_without_target_yields_a_unit_vector() {
    let (engine, store, counters, dir) = cpu_engine("cpu-handle-embed");
    let task = engine
        .enqueue(embed_task(&["Hallo"], None), TaskParams::default())
        .unwrap();
    let output = wait_output(task);
    let Ok(StepOutput::Ram(RamData::Floats(vector))) = &output else {
        panic!("embedding must succeed: {output:?}");
    };
    assert_eq!(vector.len(), 384);
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() <= 1e-4, "norm {norm}");
    assert_eq!(
        counters.snapshot().ops, vec![(DeviceClass::Cpu, OpClass::Tokenization, 1),
        (DeviceClass::Cpu, OpClass::Embedding, 1), (DeviceClass::Cpu, OpClass::Pooling,
        1), (DeviceClass::Cpu, OpClass::L2Normalization, 1),]
    );
    assert!(engine.shutdown().is_ok());
    drop(engine);
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
