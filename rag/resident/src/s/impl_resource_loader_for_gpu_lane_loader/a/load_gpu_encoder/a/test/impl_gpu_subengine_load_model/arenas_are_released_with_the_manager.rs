use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::manager_vram::managerVram;
use std::mem::drop;
use std::sync::atomic::Ordering;

#[test]
fn arenas_are_released_with_the_manager() {
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    vram.ensure_arenas().unwrap();
    assert_eq!(backend.live.load(Ordering::SeqCst), 6);
    drop(vram);
    assert_eq!(backend.live.load(Ordering::SeqCst), 0);
}
