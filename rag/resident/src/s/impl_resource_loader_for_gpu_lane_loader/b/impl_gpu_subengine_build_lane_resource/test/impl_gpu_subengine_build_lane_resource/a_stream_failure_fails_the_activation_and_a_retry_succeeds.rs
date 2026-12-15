use crate::a::arena_kind::ArenaKind;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn a_stream_failure_fails_the_activation_and_a_retry_succeeds() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    backend.streams_before_failure.store(2, SeqCst);
    let err = sub.activate().unwrap_err();
    assert!(err.contains("stream limit reached"), "{err}");
    assert!(! sub.core().is_active());
    assert!(sub.vram().arenas_ready());
    backend.streams_before_failure.store(usize::MAX, SeqCst);
    sub.activate().unwrap();
    assert!(sub.core().is_active());
    assert_eq!(lock(& backend.reserved).len(), 6);
}
