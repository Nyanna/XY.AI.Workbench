use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::subengine_fn::subengine;
use std::option::Option::None;

#[test]
fn kinds_outside_the_offers_are_never_loadedSubengine() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    assert!(! sub.is_loaded(ResourceKind::Tokenizer, None));
    assert!(! sub.is_loaded(ResourceKind::CrossEncoder, None));
}
