use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use std::ops::Fn;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::device_class::DeviceClass::Gpu;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::b::resident_task_error::ResidentTaskError::Op;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn steps_count_on_the_closer_device() {
    let data = embed_task(&["a"], None);
    let rows = || Data(Ram(Floats(vec![1.0])));
    let (mut done, done_task) = single_step(&data, TaskId(1), Pooling, rows());
    let (failing, failing_task) = single_step(&data, TaskId(2), Pooling, rows());
    let mut closer = test_closer();
    closer.device = Gpu(0);
    closer.close(&mut done, Ok(Floats(vec![1.0])));
    closer.run_each(vec![failing], |_| panic!("lost the device"));
    assert_eq!(task_output(&done_task), Ok(RamData::Floats(vec![1.0])));
    let Err(Op { device, .. }) = task_output(&failing_task) else {
        panic!("the panicking step must fail with an operation error");
    };
    assert_eq!(device, DeviceKind::GpuKind);
    assert_eq!(closer.counters.snapshot().ops, vec![(DeviceClass::Gpu(0), OpClass::Pooling, 1)]);
}
