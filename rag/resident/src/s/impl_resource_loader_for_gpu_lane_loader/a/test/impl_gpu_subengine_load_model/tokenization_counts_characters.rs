use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::b::index_write_request::IndexWriteRequest;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::f::step_output::StepOutput;
use crate::a::task_id::TaskId;
use crate::k::batch_info_for::batch_info_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
use std::ops::Index;
use std::option::Option::None;
use std::string::String;
use std::string::ToString;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::TextList;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;

#[test]
fn tokenization_counts_characters() {
    let steps = plan_steps(&embed_task(&["x"], None), TaskId(1));
    let texts = vec!["hällo".to_string(), String::new(), "ab".to_string()];
    let input = Data(Ram(TextList(texts)));
    let info = batch_info_for(&steps[0].planned, &input).unwrap();
    assert_eq!(info.seq_lengths, [5, 0, 2]);
    let floats = Data(Ram(Floats(vec![1.0])));
    assert_eq!(batch_info_for(&steps[0].planned, &floats), None);
}
