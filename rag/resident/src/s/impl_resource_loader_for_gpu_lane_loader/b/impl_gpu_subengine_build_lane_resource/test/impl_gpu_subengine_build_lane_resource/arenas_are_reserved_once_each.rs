use crate::c::access_region::AccessRegion;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
use std::iter::Iterator;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn arenas_are_reserved_once_each() {
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    assert!(! vram.arenas_ready());
    assert!(vram.arena_region(ArenaKind::Weights).is_none());
    vram.ensure_arenas().unwrap();
    assert!(vram.arenas_ready());
    let order: Vec<ArenaKind> = lock(&backend.reserved)
        .iter()
        .map(|(_, k)| *k)
        .collect();
    assert_eq!(order, ArenaKind::ALL.to_vec());
    assert_eq!(backend.live.load(Ordering::SeqCst), 6);
    vram.ensure_arenas().unwrap();
    assert_eq!(lock(& backend.reserved).len(), 6);
    let caps = configFixture().arenas;
    for kind in ArenaKind::ALL {
        let region = vram.arena_region(kind).unwrap();
        assert_eq!(region.len() as u64, caps.get(kind), "{kind:?}");
    }
    assert_eq!(vram.ordinal(), 0);
}
