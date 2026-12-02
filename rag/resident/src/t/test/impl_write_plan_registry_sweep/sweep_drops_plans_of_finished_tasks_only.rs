use crate::a::task_id::TaskId;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::write_plan_registry::WritePlanRegistry;

#[test]
fn sweep_drops_plans_of_finished_tasks_only() {
    let registry = WritePlanRegistry::new();
    let enqueued = task_handle(embed_task(&["a"], None));
    let running = task_handle(embed_task(&["a"], None));
    let failed = task_handle(embed_task(&["a"], None));
    let cancelled = task_handle(embed_task(&["a"], None));
    running.claim().unwrap();
    failed.claim().unwrap();
    failed.complete(Err(ResidentTaskError::Cancelled)).unwrap();
    assert!(cancelled.cancel());
    for (id, task) in [(1, &enqueued), (2, &running), (3, &failed), (4, &cancelled)] {
        registry.insert(TaskId(id), task, write_request(1));
    }
    assert_eq!(registry.sweep(), 2);
    assert_eq!(registry.len(), 2);
    assert!(registry.take(TaskId(1)).is_some());
    assert!(registry.take(TaskId(2)).is_some());
    assert_eq!(registry.sweep(), 0);
}
