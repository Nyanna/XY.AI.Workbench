use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::cpu_engine::cpu_engine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::wait_output::wait_output;
use std::default::Default;
use std::fs;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Mul;
use std::option::Option::None;
use std::result::Result::Ok;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use std::fs::remove_dir_all;

#[test]
fn embed_without_target_yields_a_unit_vector() {
    let (engine, store, counters, dir) = cpu_engine("cpu-handle-embed");
    let task = engine
        .enqueue(embed_task(&["Hallo"], None), TaskParams::default())
        .unwrap();
    let output = wait_output(task);
    let Ok(Ram(Floats(vector))) = &output else {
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
    let _ = remove_dir_all(&dir);
}
