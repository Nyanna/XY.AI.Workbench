use crate::a::task_id::TaskId;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::write_plan_registry::WritePlanRegistry;

#[test]
fn insert_replaces_the_plan_of_the_same_task() {
    let registry = WritePlanRegistry::new();
    let task = task_handle(embed_task(&["a"], None));
    registry.insert(TaskId(1), &task, write_request(1));
    assert_eq!(registry.insert(TaskId(1), &task, write_request(3)), Some(write_request(1)));
    assert_eq!(registry.len(), 1);
    assert_eq!(registry.take(TaskId(1)), Some(write_request(3)));
}
