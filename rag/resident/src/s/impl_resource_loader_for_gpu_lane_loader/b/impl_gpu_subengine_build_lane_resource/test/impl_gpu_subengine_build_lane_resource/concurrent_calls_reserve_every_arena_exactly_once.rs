use crate::a::arena_kind::ArenaKind;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
use std::thread;

#[test]
fn concurrent_calls_reserve_every_arena_exactly_once() {
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| vram.ensure_arenas().unwrap());
        }
    });
    assert_eq!(lock(& backend.reserved).len(), 6);
    for kind in ArenaKind::ALL {
        assert_eq!(backend.reserve_count(kind), 1, "{kind:?}");
    }
}
