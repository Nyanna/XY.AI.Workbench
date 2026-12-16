use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use crate::g::chain_input::ChainInput::Data;
use crate::d::ram_data::RamData::TextList;
use crate::f::step_output::StepOutput::Ram;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn embed_yields_texts_and_write_plan() {
    let (input, plan) = embed_task(&["x", "y"], Some(write_request(2))).into_parts();
    let Data(Ram(TextList(texts))) = input else {
        panic!("embed must start with a text list");
    };
    assert_eq!(texts, ["x", "y"]);
    assert_eq!(plan, Some(write_request(2)));
    let (_, plan) = embed_task(&["x"], None).into_parts();
    assert_eq!(plan, None);
}
