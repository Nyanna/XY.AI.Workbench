use crate::b::arena_capacities::ArenaCapacities;
use crate::e::gpu_config::GpuConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mib_fixture::MIBFixture;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;
use std::default::Default;

/// Small arenas that fit the mock device.
pub(crate) fn configFixture() -> GpuConfig {
    let mut cfg = GpuConfig::default();
    cfg.arenas.set(Weights, MIBFixture);
    cfg.arenas.set(IndexSegments, 2 * MIBFixture);
    cfg.arenas.set(Workspace, 64 * 1024);
    cfg.arenas.set(Staging, 64 * 1024);
    cfg.arenas.set(ParameterBlock, 64 * 1024);
    cfg.arenas.set(MappedHost, 64 * 1024);
    cfg.headroom = 0;
    cfg
}
