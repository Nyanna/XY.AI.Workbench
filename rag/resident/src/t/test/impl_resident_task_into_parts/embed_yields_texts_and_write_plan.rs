use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::write_request::write_request;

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
