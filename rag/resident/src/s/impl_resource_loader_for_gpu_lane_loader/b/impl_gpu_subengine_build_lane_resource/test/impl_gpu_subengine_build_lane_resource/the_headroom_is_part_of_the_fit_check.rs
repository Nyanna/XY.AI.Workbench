use crate::a::arena_kind::ArenaKind;
use crate::a::budget_error::BudgetError;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
use crate::a::lock::lock;
use std::clone::Clone;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn the_headroom_is_part_of_the_fit_check() {
    let backend = MockBackendFixture::single();
    let mut cfg = configFixture();
    cfg.headroom = 62 * MIBFixture;
    let vram = VramManager::new(0, Arc::clone(&backend) as Arc<dyn GpuBackendBackend>, &cfg);
    backend.free.store(64 * MIBFixture, Ordering::SeqCst);
    assert!(matches!(vram.ensure_arenas(), Err(GpuError::Budget(_))));
    assert!(lock(& backend.reserved).is_empty());
}
