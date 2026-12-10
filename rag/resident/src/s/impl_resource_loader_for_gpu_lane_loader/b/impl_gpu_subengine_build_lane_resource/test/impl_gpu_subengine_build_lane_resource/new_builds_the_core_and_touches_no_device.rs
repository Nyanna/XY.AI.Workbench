use crate::a::arena_kind::ArenaKind;
use crate::a::device_handle::DeviceHandle;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::priority::Priority;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;

#[test]
fn new_builds_the_core_and_touches_no_device() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    assert!(lock(& backend.streams).is_empty());
    assert!(lock(& backend.reserved).is_empty());
    assert!(lock(& backend.retained).is_empty());
    assert!(! sub.core().is_active());
    assert!(! sub.vram().arenas_ready());
    assert_eq!(sub.name(), "gpu:0");
    assert_eq!(sub.device(), DeviceHandle::Gpu(0));
    assert_eq!(sub.info().ordinal, 0);
    assert_eq!(sub.compute_units(), sub.info().multiprocessors);
    assert_eq!(
        sub.offers(), vec![ResourceKind::Encoder, ResourceKind::Scorer,
        ResourceKind::Index]
    );
}
