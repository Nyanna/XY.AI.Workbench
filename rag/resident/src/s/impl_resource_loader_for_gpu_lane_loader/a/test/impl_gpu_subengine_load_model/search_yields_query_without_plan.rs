use crate::g::chain_input::ChainInput;
use crate::b::index_write_request::IndexWriteRequest;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::search_task::search_task;

#[test]
fn search_yields_query_without_plan() {
    let (input, plan) = search_task(4).into_parts();
    let ChainInput::Data(StepOutput::Ram(RamData::Floats(query))) = input else {
        panic!("search must start with the query vector");
    };
    assert_eq!(query, [0.6, 0.8, 0.0]);
    assert!(plan.is_none());
}
