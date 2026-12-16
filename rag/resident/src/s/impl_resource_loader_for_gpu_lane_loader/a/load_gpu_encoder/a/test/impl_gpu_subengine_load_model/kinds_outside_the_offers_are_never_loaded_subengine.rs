use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::subengine_fn::subengine;
use std::option::Option::None;

#[test]
fn kinds_outside_the_offers_are_never_loadedSubengine() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    assert!(! sub.is_loaded(ResourceKind::Tokenizer, None));
    assert!(! sub.is_loaded(ResourceKind::CrossEncoder, None));
}
