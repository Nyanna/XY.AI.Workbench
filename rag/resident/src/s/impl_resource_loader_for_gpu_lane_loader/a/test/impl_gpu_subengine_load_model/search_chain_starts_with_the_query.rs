use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::m::resident_values::ResidentValues;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::g::task_spec::TaskSpec;
use crate::j::value_builder::ValueBuilder;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::Some;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn search_chain_starts_with_the_query() {
    let data = search_task(4);
    let steps = plan_steps(&data, TaskId(8));
    let plans = WritePlanRegistry::new();
    let values = ResidentValues { late: LateSink::new(), plans: plans.clone() };
    let (built, batch) = values.build(&task_handle(data.clone()), data.clone(), &data.spec(), &steps);
    assert_eq!(built.step.node.operation.kind(), OperationKind::Similarity);
    assert_eq!(built.step.rest.len(), 1);
    assert_eq!(built.step.rest[0].node.operation.kind(), OperationKind::TopK);
    assert_eq!(built.step.rest[0].node.operation.descriptor.params.top_k, Some(4));
    let Data(Ram(Floats(query))) = &built.step.node.input else {
        panic!("similarity must receive the query vector");
    };
    assert_eq!(query, &[0.6, 0.8, 0.0]);
    assert!(batch.is_none());
    assert_eq!(plans.len(), 0);
}
