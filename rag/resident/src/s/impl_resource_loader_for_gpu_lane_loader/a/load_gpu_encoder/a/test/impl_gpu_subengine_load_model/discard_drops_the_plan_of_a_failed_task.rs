use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::e::task_inner::TaskInner;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::option::Option::None;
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
