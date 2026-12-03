use crate::a::index_id::IndexId;
use crate::a::operation_kind::OperationKind;
use crate::a::precision::Precision;
use crate::a::scoring::Scoring;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_task::ResidentTask;

/// Similarity step of task `id` that scores `query` against index `docs`.
pub(crate) fn similarity_step_of(
    scoring: Scoring,
    query: &[f32],
    id: u64,
) -> (ResidentStep, ResidentTaskHandle) {
    let task = ResidentTask::Search {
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
        OperationKind::Similarity,
        ChainInput::Data(StepOutput::Ram(RamData::Floats(query.to_vec()))),
    )
}
