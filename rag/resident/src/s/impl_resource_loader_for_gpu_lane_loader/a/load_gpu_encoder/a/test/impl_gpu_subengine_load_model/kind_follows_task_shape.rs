use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::a::task_result_kind::TaskResultKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn kind_follows_task_shape() {
    assert_eq!(
        embed_task(&["a"], None).result_kind(384),
        TaskResultKind::Embeddings { dim: 384 }
    );
    assert_eq!(
        embed_task(&["a"], Some(write_request(1))).result_kind(384),
        TaskResultKind::EntryRefs
    );
    assert_eq!(search_task(1).result_kind(384), TaskResultKind::Hits);
}
