use crate::a::batch_key::BatchKey;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::c::resident_task::ResidentTask;
use crate::a::task_id::TaskId;
use crate::j::batch_key_for::batch_key_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::Tokenization;
use std::iter::Extend;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn encoder_steps_are_keyed_by_kind_and_model() {
    let model = e5_model();
    let mut steps = plan_steps(&embed_task(&["a"], Some(write_request(1))), TaskId(1));
    steps.extend(plan_steps(&search_task(3), TaskId(2)));
    for step in &steps {
        let key = batch_key_for(&step.planned);
        match step.planned.kind() {
            Tokenization => {
                assert_eq!(key, Some(BatchKey(format!("Tokenization/{}", model.0))));
            }
            Embedding => {
                assert_eq!(key, Some(BatchKey(format!("Embedding/{}", model.0))));
            }
            other => assert_eq!(key, None, "{other:?}"),
        }
    }
}
