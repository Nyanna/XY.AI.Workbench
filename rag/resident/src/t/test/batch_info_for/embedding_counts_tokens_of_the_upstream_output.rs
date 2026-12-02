use crate::a::output_handle::OutputHandle;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::batch_info_for::batch_info_for;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::search_task::search_task;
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
