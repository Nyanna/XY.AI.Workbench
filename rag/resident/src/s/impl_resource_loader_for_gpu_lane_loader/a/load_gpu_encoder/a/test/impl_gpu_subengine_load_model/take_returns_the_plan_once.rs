use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;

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
