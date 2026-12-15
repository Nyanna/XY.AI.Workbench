use crate::c::access_region::AccessRegion;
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
use crate::a::arena_kind::ArenaKind::Staging;

#[test]
fn a_backend_failure_releases_the_reserved_arenas_and_is_not_cached() {
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    *lock(&backend.fail_reserve) = Some(Staging);
    let err = vram.ensure_arenas().unwrap_err();
    assert!(matches!(err, GpuError::Backend(_)), "{err:?}");
    assert_eq!(backend.live.load(Ordering::SeqCst), 0);
    assert!(! vram.arenas_ready());
    assert!(vram.arena_region(ArenaKind::Weights).is_none());
    *lock(&backend.fail_reserve) = None;
    vram.ensure_arenas().unwrap();
    assert_eq!(backend.live.load(Ordering::SeqCst), 6);
}
