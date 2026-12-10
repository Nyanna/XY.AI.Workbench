use crate::g::chain_input::ChainInput;
use crate::b::index_write_request::IndexWriteRequest;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn embed_yields_texts_and_write_plan() {
    let (input, plan) = embed_task(&["x", "y"], Some(write_request(2))).into_parts();
    let ChainInput::Data(StepOutput::Ram(RamData::TextList(texts))) = input else {
        panic!("embed must start with a text list");
    };
    assert_eq!(texts, ["x", "y"]);
    assert_eq!(plan, Some(write_request(2)));
    let (_, plan) = embed_task(&["x"], None).into_parts();
    assert_eq!(plan, None);
}
