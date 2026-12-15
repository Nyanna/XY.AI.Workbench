use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::a::index_id::IndexId;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::similarity_step_of::similarity_step_of;
use std::convert::Into;
use std::option::Option::Some;
use crate::a::scoring::Scoring::Cosine;
use crate::d::ram_data::RamData::TextList;
use crate::d::scope::Scope::Prefix;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

pub(crate) fn broken(case: usize, id: u64) -> (ResidentStep, ResidentTaskHandle) {
    let mut query = vec![0.5; 384];
    if case == 0 {
        query = vec![1.0; 3];
    }
    let (mut step, task) = similarity_step_of(Cosine, &query, id);
    let operation = &mut step.step.node.operation;
    match case {
        1 => operation.config.scorer = Some("Manhattan".into()),
        2 => operation.descriptor.params.requirements.index = Some(IndexId("other".into())),
        3 => operation.config.scope = Some(Prefix { bytes: vec![1] }),
        4 => step.step.node.input = Data(Ram(TextList(vec![]))),
        _ => {}
    }
    (step, task)
}
