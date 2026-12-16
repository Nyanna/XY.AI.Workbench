use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use crate::b::resident_task_error::ResidentTaskError::Cancelled;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn sweep_drops_plans_of_finished_tasks_only() {
    let registry = WritePlanRegistry::new();
    let enqueued = task_handle(embed_task(&["a"], None));
    let running = task_handle(embed_task(&["a"], None));
    let failed = task_handle(embed_task(&["a"], None));
    let cancelled = task_handle(embed_task(&["a"], None));
    running.claim().unwrap();
    failed.claim().unwrap();
    failed.complete(Err(Cancelled)).unwrap();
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
