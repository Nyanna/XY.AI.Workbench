use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::n::rows_step::rows_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use std::cmp::PartialEq;
use std::ops::Fn;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::b::resident_task_error::ResidentTaskError::Op;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn panic_fails_only_its_own_step() {
    let data = embed_task(&["a"], None);
    let rows = || Data(Ram(Floats(vec![3.0, 4.0])));
    let (first, first_task) = single_step(&data, TaskId(1), Pooling, rows());
    let (second, second_task) = single_step(&data, TaskId(2), Pooling, rows());
    let closer = test_closer();
    closer.run_each(vec![first, second], |step| {
        if step.step.node.task_id == TaskId(1) {
            panic!("broken row");
        }
        rows_step(step, 2)
    });
    let Err(Op { kind, device, reason }) = task_output(&first_task) else {
        panic!("the panicking step must fail with an operation error");
    };
    assert_eq!((kind, device), (OperationKind::Pooling, DeviceKind::CpuKind));
    assert!(reason.contains("broken row"), "{reason}");
    assert_eq!(task_output(&second_task), Ok(RamData::Floats(vec![3.0, 4.0])));
    assert_eq!(closer.counters.snapshot().ops, vec![(DeviceClass::Cpu, OpClass::Pooling, 1)]);
}
