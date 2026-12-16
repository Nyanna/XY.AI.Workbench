use crate::b::batch_info::BatchInfo;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::m::resident_values::ResidentValues;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::e::task_inner::TaskInner;
use crate::g::task_spec::TaskSpec;
use crate::j::value_builder::ValueBuilder;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use crate::g::chain_input::ChainInput::Upstream;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn nodes_are_chained_through_upstream_outputs() {
    let data = embed_task(&["a"], Some(write_request(1)));
    let steps = plan_steps(&data, TaskId(2));
    let values = ResidentValues { late: LateSink::new(), plans: WritePlanRegistry::new() };
    let task = task_handle(data.clone());
    let (built, _) = values.build(&task, data.clone(), &data.spec(), &steps);
    assert!(!built.step.node.ends_chain);
    let mut previous = Arc::clone(&built.step.node.output);
    for (planned, step) in built.step.rest.iter().zip(&steps[1..]) {
        let Upstream(handle) = &planned.node.input else {
            panic!("follow-up steps must read their predecessor");
        };
        assert!(Arc::ptr_eq(&handle.cell, &previous));
        assert_eq!(planned.node.materialize, step.meta.materialize);
        assert_eq!(planned.placement.descriptor, step.meta.descriptor);
        assert_eq!(planned.node.task_id, TaskId(2));
        assert!(Arc::ptr_eq(&planned.node.task.inner, &task.inner));
        previous = Arc::clone(&planned.node.output);
    }
    assert!(built.step.rest.last().unwrap().node.ends_chain);
}
