use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::operation_kind::OperationKind;
use crate::a::output_handle::OutputHandle;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::f::step_output::StepOutput;
use crate::a::task_id::TaskId;
use crate::k::batch_info_for::batch_info_for;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::OnceLock;

#[test]
fn embedding_counts_tokens_of_the_upstream_output() {
    let steps = plan_steps(&embed_task(&["x"], None), TaskId(1));
    let embedding = &steps[1].planned;
    assert_eq!(embedding.kind(), OperationKind::Embedding);
    let cell = Arc::new(OnceLock::new());
    let input = ChainInput::Upstream(OutputHandle { cell: Arc::clone(&cell) });
    assert_eq!(batch_info_for(embedding, &input), None);
    cell.set(StepOutput::Ram(RamData::TokenSequences(vec![vec![0, 5, 2], vec![0, 2]])))
        .unwrap();
    let info = batch_info_for(embedding, &input).unwrap();
    assert_eq!(info.seq_lengths, [3, 2]);
    let search = plan_steps(&search_task(2), TaskId(2));
    let query = ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0])));
    assert_eq!(batch_info_for(&search[0].planned, &query), None);
}
