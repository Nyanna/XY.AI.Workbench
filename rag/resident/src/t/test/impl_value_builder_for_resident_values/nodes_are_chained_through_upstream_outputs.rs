use crate::a::task_id::TaskId;
use crate::g::chain_input::ChainInput;
use crate::j::value_builder::ValueBuilder;
use crate::l::late_sink::LateSink;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::resident_values::ResidentValues;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;

#[test]
fn nodes_are_chained_through_upstream_outputs() {
    let data = embed_task(&["a"], Some(write_request(1)));
    let steps = plan_steps(&data, TaskId(2));
    let values = ResidentValues { late: LateSink::new(), plans: WritePlanRegistry::new() };
    let task = task_handle(data.clone());
    let (built, _) = values.build(&task, data.clone(), &data.spec(), &steps);
    assert!(!built.step.node.ends_chain);
    let mut previous = Arc::clone(&built.step.node.output);
    for (planned, step) in built.step.rest.iter().zip(&steps[1..]) {
        let ChainInput::Upstream(handle) = &planned.node.input else {
            panic!("follow-up steps must read their predecessor");
        };
        assert!(Arc::ptr_eq(&handle.cell, &previous));
        assert_eq!(planned.node.materialize, step.meta.materialize);
        assert_eq!(planned.placement.descriptor, step.meta.descriptor);
        assert_eq!(planned.node.task_id, TaskId(2));
        assert!(Arc::ptr_eq(&planned.node.task.inner, &task.inner));
        previous = Arc::clone(&planned.node.output);
    }
    assert!(built.step.rest.last().unwrap().node.ends_chain);
}
