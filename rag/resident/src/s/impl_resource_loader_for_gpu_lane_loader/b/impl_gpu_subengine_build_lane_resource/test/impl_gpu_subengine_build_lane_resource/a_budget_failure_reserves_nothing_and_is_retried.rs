use crate::a::arena_kind::ArenaKind;
use crate::a::budget_error::BudgetError;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
use std::sync::atomic::Ordering;

#[test]
fn a_budget_failure_reserves_nothing_and_is_retried() {
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    backend.free.store(MIBFixture, Ordering::SeqCst);
    let err = vram.ensure_arenas().unwrap_err();
    assert!(matches!(err, GpuError::Budget(BudgetError::DoesNotFit { .. })), "{err:?}");
    assert!(lock(& backend.reserved).is_empty());
    assert!(! vram.arenas_ready());
    backend.free.store(64 * MIBFixture, Ordering::SeqCst);
    vram.ensure_arenas().unwrap();
    assert!(vram.arenas_ready());
}
