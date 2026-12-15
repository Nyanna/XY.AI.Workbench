use crate::a::batch_key::BatchKey;
use crate::b::batch_payload::BatchPayload;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::TextList;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn other_steps_have_no_sequences() {
    let data = embed_task(&["abc"], Some(write_request(1)));
    let texts = Data(Ram(TextList(vec!["abc".into()])));
    let (tokenize, _task) = single_step(&data, TaskId(1), Tokenization, texts);
    assert!(tokenize.sequences().is_empty());
    assert_eq!(
        tokenize.batch_key(),
        Some(BatchKey(format!("Tokenization/{}", e5_model().0)))
    );
    let floats = Data(Ram(Floats(vec![1.0; 4])));
    let (write, _task) = single_step(&data, TaskId(1), IndexWrite, floats);
    assert!(write.sequences().is_empty());
    assert_eq!(write.batch_key(), None);
}
