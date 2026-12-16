use crate::a::arena_kind::ArenaKind;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::priority::Priority;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::subengine_fn::subengine;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn an_activation_failure_is_not_cached() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    backend.free.store(1 << 20, SeqCst);
    let err = sub.activate().unwrap_err();
    assert!(err.contains("Budget"), "{err}");
    assert!(! sub.core().is_active());
    assert!(lock(& backend.streams).is_empty());
    assert!(lock(& backend.reserved).is_empty());
    backend.free.store(64 << 20, SeqCst);
    sub.activate().unwrap();
    assert!(sub.core().is_active());
}
