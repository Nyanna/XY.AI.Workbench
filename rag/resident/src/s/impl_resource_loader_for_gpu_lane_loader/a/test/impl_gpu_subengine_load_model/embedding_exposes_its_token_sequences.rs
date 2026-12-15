use crate::a::batch_key::BatchKey;
use crate::b::batch_payload::BatchPayload;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use std::clone::Clone;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::d::ram_data::RamData::TextList;
use crate::d::ram_data::RamData::TokenSequences;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;
use crate::g::chain_input::ChainInput::Upstream;

#[test]
fn embedding_exposes_its_token_sequences() {
    let data = embed_task(&["a", "b"], None);
    let sequences = vec![vec![0, 7, 2], vec![0, 2]];
    let input = Data(Ram(TokenSequences(sequences.clone())));
    let (direct, _task) = single_step(&data, TaskId(1), Embedding, input);
    assert_eq!(direct.sequences(), sequences.as_slice());
    assert_eq!(direct.batch_key(), Some(BatchKey(format!("Embedding/{}", e5_model().0))));

    let (tokenize, _task) = single_step(
        &data,
        TaskId(2),
        Tokenization,
        Data(Ram(TextList(vec!["a".into(), "b".into()]))),
    );
    let upstream = Upstream(tokenize.step.node.output_handle());
    let (embed, _task) = single_step(&data, TaskId(2), Embedding, upstream);
    assert!(embed.sequences().is_empty());
    assert!(tokenize
        .step
        .node
        .set_output(StepOutput::Ram(RamData::TokenSequences(sequences.clone())))
        .is_ok());
    assert_eq!(embed.sequences(), sequences.as_slice());
}
