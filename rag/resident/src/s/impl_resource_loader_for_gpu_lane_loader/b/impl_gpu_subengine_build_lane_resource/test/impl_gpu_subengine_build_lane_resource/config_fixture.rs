use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::e::gpu_config::GpuConfig;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
use std::default::Default;

/// Small arenas that fit the mock device.
pub(crate) fn configFixture() -> GpuConfig {
    let mut cfg = GpuConfig::default();
    cfg.arenas.set(ArenaKind::Weights, MIBFixture);
    cfg.arenas.set(ArenaKind::IndexSegments, 2 * MIBFixture);
    cfg.arenas.set(ArenaKind::Workspace, 64 * 1024);
    cfg.arenas.set(ArenaKind::Staging, 64 * 1024);
    cfg.arenas.set(ArenaKind::ParameterBlock, 64 * 1024);
    cfg.arenas.set(ArenaKind::MappedHost, 64 * 1024);
    cfg.headroom = 0;
    cfg
}
