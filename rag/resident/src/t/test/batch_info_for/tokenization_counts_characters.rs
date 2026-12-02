use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::batch_info_for::batch_info_for;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::plan_steps::plan_steps;

#[test]
fn tokenization_counts_characters() {
    let steps = plan_steps(&embed_task(&["x"], None), TaskId(1));
    let texts = vec!["hällo".to_string(), String::new(), "ab".to_string()];
    let input = ChainInput::Data(StepOutput::Ram(RamData::TextList(texts)));
    let info = batch_info_for(&steps[0].planned, &input).unwrap();
    assert_eq!(info.seq_lengths, [5, 0, 2]);
    let floats = ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0])));
    assert_eq!(batch_info_for(&steps[0].planned, &floats), None);
}
