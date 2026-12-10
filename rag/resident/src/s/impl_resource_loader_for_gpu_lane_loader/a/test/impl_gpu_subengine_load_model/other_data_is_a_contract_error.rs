use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::n::top_k_step::top_k_step;
use std::convert::Into;
use std::result::Result::Err;

#[test]
fn other_data_is_a_contract_error() {
    let (step, _task) = single_step(
        &search_task(3),
        TaskId(2),
        OperationKind::TopK,
        ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0]))),
    );
    assert_eq!(
        top_k_step(&step),
        Err(ResidentTaskError::Contract("TopK expects a hit list".into()))
    );
}
