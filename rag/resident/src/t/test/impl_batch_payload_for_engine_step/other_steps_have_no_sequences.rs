use crate::a::batch_key::BatchKey;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::b::batch_payload::BatchPayload;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::write_request::write_request;

#[test]
fn other_steps_have_no_sequences() {
    let data = embed_task(&["abc"], Some(write_request(1)));
    let texts = ChainInput::Data(StepOutput::Ram(RamData::TextList(vec!["abc".into()])));
    let (tokenize, _task) = single_step(&data, TaskId(1), OperationKind::Tokenization, texts);
    assert!(tokenize.sequences().is_empty());
    assert_eq!(
        tokenize.batch_key(),
        Some(BatchKey(format!("Tokenization/{}", e5_model().0)))
    );
    let floats = ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![1.0; 4])));
    let (write, _task) = single_step(&data, TaskId(1), OperationKind::IndexWrite, floats);
    assert!(write.sequences().is_empty());
    assert_eq!(write.batch_key(), None);
}
