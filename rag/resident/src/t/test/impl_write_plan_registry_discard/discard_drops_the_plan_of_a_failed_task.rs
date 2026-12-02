use crate::a::task_id::TaskId;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;

#[test]
fn discard_drops_the_plan_of_a_failed_task() {
    let registry = WritePlanRegistry::new();
    let task = task_handle(embed_task(&["a"], None));
    registry.insert(TaskId(1), &task, write_request(1));
    registry.insert(TaskId(2), &task, write_request(1));
    assert_eq!(Arc::strong_count(&task.inner), 3);
    assert!(registry.discard(TaskId(1)));
    assert!(!registry.discard(TaskId(1)));
    assert_eq!(registry.take(TaskId(1)), None);
    assert_eq!(registry.len(), 1);
    assert_eq!(Arc::strong_count(&task.inner), 2);
}
