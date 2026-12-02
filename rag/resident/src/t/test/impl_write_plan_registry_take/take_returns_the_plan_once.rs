use crate::a::task_id::TaskId;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::write_plan_registry::WritePlanRegistry;

#[test]
fn take_returns_the_plan_once() {
    let registry = WritePlanRegistry::new();
    let shared = registry.clone();
    let task = task_handle(embed_task(&["a", "b"], None));
    assert!(registry.insert(TaskId(1), &task, write_request(2)).is_none());
    assert_eq!(shared.len(), 1);
    assert_eq!(shared.take(TaskId(2)), None);
    assert_eq!(shared.take(TaskId(1)), Some(write_request(2)));
    assert_eq!(registry.take(TaskId(1)), None);
    assert_eq!(registry.len(), 0);
}
