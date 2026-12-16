use crate::b::arena_capacities::ArenaCapacities;
use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mib_fixture::MIBFixture;
use crate::f::subengine::Subengine;
use crate::j::vram_manager::VramManager;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::as_dyn::as_dyn;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::real::real;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::shared::shared;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn an_oversized_configuration_is_rejected_by_the_real_budget() {
    let backend = real();
    backend.retain_primary_context(0).unwrap();
    let info = backend.devices().unwrap().remove(0);
    let mut cfg = configFixture();
    cfg.arenas.set(Weights, info.total_memory + MIBFixture);
    let sub = GpuSubengine::new(info, as_dyn(&backend), shared(), cfg).unwrap();
    let err = sub.activate().unwrap_err();
    assert!(err.contains("Budget"), "{err}");
    assert!(! sub.vram().arenas_ready());
}
