use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::c::resident_task::ResidentTask;
use crate::n::step_closer::StepCloser;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::n::rows_step::rows_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::g::chain_input::ChainInput::Data;
use crate::a::operation_kind::OperationKind::Pooling;
use crate::d::ram_data::RamData::Floats;
use crate::b::resident_task_error::ResidentTaskError::Op;
use crate::f::step_output::StepOutput::Ram;
use std::cmp::PartialEq;
use std::ops::Fn;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;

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
    assert_eq!((kind, device), (Pooling, DeviceKind::Cpu));
    assert!(reason.contains("broken row"), "{reason}");
    assert_eq!(task_output(&second_task), Ok(Floats(vec![3.0, 4.0])));
    assert_eq!(closer.counters.snapshot().ops, vec![(DeviceClass::Cpu, OpClass::Pooling, 1)]);
}
