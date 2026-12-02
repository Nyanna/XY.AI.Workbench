use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::j::value_builder::ValueBuilder;
use crate::l::late_sink::LateSink;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_values::ResidentValues;
use crate::t::write_plan_registry::WritePlanRegistry;

#[test]
fn search_chain_starts_with_the_query() {
    let data = search_task(4);
    let steps = plan_steps(&data, TaskId(8));
    let plans = WritePlanRegistry::new();
    let values = ResidentValues { late: LateSink::new(), plans: plans.clone() };
    let (built, batch) = values.build(&task_handle(data.clone()), data.clone(), &data.spec(), &steps);
    assert_eq!(built.step.node.operation.kind(), OperationKind::Similarity);
    assert_eq!(built.step.rest.len(), 1);
    assert_eq!(built.step.rest[0].node.operation.kind(), OperationKind::TopK);
    assert_eq!(built.step.rest[0].node.operation.descriptor.params.top_k, Some(4));
    let ChainInput::Data(StepOutput::Ram(RamData::Floats(query))) = &built.step.node.input else {
        panic!("similarity must receive the query vector");
    };
    assert_eq!(query, &[0.6, 0.8, 0.0]);
    assert!(batch.is_none());
    assert_eq!(plans.len(), 0);
}
