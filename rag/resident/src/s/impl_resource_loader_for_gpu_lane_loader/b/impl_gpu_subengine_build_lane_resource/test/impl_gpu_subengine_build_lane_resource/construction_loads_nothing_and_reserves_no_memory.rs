use crate::a::arena_kind::ArenaKind;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::priority::Priority;
use crate::i::subengine_core::SubengineCore;
use crate::j::vram_manager::VramManager;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::build_device::buildDevice;
use crate::a::lock::lock;
use std::option::Option::None;

#[test]
fn construction_loads_nothing_and_reserves_no_memory() {
    let backend = MockBackendFixture::new(&[0, 1]);
    let manager = buildDevice(&backend, None).unwrap();
    assert!(lock(& backend.reserved).is_empty());
    assert!(lock(& backend.streams).is_empty());
    for engine in manager.subengines() {
        assert!(! engine.core().is_active());
        assert!(! engine.vram().arenas_ready());
    }
}
