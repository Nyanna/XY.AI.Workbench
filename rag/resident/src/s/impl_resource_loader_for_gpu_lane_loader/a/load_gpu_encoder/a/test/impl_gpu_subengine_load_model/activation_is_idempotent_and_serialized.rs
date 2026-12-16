use crate::a::arena_kind::ArenaKind;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::priority::Priority;
use crate::f::subengine::Subengine;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::subengine_fn::subengine;
use std::thread::scope as thread_scope;

#[test]
fn activation_is_idempotent_and_serialized() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    thread_scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| sub.activate().unwrap());
        }
    });
    sub.activate().unwrap();
    assert_eq!(lock(& backend.reserved).len(), 6);
    assert_eq!(lock(& backend.streams).len(), 5);
}
