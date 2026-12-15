use crate::a::arena_kind::ArenaKind;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::thread;
use crate::a::arena_kind::ArenaKind::MappedHost;

#[test]
fn concurrent_calls_see_a_failure_and_a_later_retry_succeeds() {
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    *lock(&backend.fail_reserve) = Some(MappedHost);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| assert!(vram.ensure_arenas().is_err()));
        }
    });
    assert_eq!(backend.live.load(Ordering::SeqCst), 0);
    *lock(&backend.fail_reserve) = None;
    vram.ensure_arenas().unwrap();
}
