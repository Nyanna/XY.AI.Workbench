use crate::g::chain_input::ChainInput;
use crate::c::claim_queue::ClaimQueue;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::d::queue::Queue;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use std::cmp::PartialEq;
use std::convert::Into;
use std::ops::Fn;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn failure_withdraws_pending_steps_of_the_task() {
    let data = embed_task(&["a"], None);
    let rows = || ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0])));
    let (mut failing, failing_task) = single_step(
        &data,
        TaskId(1),
        OperationKind::Pooling,
        rows(),
    );
    failing.step.context = TaskContext::new(TaskId(1), 3, 2);
    let (pending, _) = single_step(
        &data,
        TaskId(1),
        OperationKind::L2Normalization,
        rows(),
    );
    let (other, _) = single_step(
        &data,
        TaskId(9),
        OperationKind::L2Normalization,
        rows(),
    );
    let closer = test_closer();
    let meta = |id| plan_steps(&data, id).pop().unwrap().meta;
    let _pending = closer.shared.as_ref().unwrap().push(meta(TaskId(1)), pending);
    let _other = closer.own.push(meta(TaskId(9)), other);
    closer
        .run_each(
            vec![failing],
            |_| Err(ResidentTaskError::Contract("bad rows".into())),
        );
    assert_eq!(
        task_output(& failing_task), Err(ResidentTaskError::Contract("bad rows".into()))
    );
    assert!(closer.shared.as_ref().unwrap().take_where(| _ | true).is_none());
    assert!(closer.own.take_where(| m | m.task_id == TaskId(9)).is_some());
    assert!(closer.counters.snapshot().ops.is_empty());
}
