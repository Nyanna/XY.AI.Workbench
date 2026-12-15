use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::operation_kind::OperationKind;
use crate::a::precision::Precision;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::a::scoring::Scoring;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use std::convert::Into;
use std::default::Default;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::c::resident_task::ResidentTask::Search;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

/// Similarity step of task `id` that scores `query` against index `docs`.
pub(crate) fn similarity_step_of(
    scoring: Scoring,
    query: &[f32],
    id: u64,
) -> (ResidentStep, ResidentTaskHandle) {
    let task = Search {
        query: query.to_vec(),
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k: 5,
        scoring,
        precision: Precision::default(),
    };
    single_step(
        &task,
        TaskId(id),
        Similarity,
        Data(Ram(Floats(query.to_vec()))),
    )
}
