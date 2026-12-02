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

#[test]
fn embedding_exposes_its_token_sequences() {
    let data = embed_task(&["a", "b"], None);
    let sequences = vec![vec![0, 7, 2], vec![0, 2]];
    let input = ChainInput::Data(StepOutput::Ram(RamData::TokenSequences(sequences.clone())));
    let (direct, _task) = single_step(&data, TaskId(1), OperationKind::Embedding, input);
    assert_eq!(direct.sequences(), sequences.as_slice());
    assert_eq!(direct.batch_key(), Some(BatchKey(format!("Embedding/{}", e5_model().0))));

    let (tokenize, _task) = single_step(
        &data,
        TaskId(2),
        OperationKind::Tokenization,
        ChainInput::Data(StepOutput::Ram(RamData::TextList(vec!["a".into(), "b".into()]))),
    );
    let upstream = ChainInput::Upstream(tokenize.step.node.output_handle());
    let (embed, _task) = single_step(&data, TaskId(2), OperationKind::Embedding, upstream);
    assert!(embed.sequences().is_empty());
    assert!(tokenize
        .step
        .node
        .set_output(StepOutput::Ram(RamData::TokenSequences(sequences.clone())))
        .is_ok());
    assert_eq!(embed.sequences(), sequences.as_slice());
}
