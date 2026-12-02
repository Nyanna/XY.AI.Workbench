use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::resident_fixtures::search_task::search_task;

#[test]
fn search_yields_query_without_plan() {
    let (input, plan) = search_task(4).into_parts();
    let ChainInput::Data(StepOutput::Ram(RamData::Floats(query))) = input else {
        panic!("search must start with the query vector");
    };
    assert_eq!(query, [0.6, 0.8, 0.0]);
    assert!(plan.is_none());
}
