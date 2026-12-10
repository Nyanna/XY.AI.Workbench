use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::e::gpu_config::GpuConfig;
use crate::a::mib_arenas::MIBArenas;
use std::default::Default;

/// GPU configuration with `index_bytes` for the VRAM index segments and `workspace_bytes` for
/// step outputs that stay on the device; the other arenas get small fixed capacities.
pub(crate) fn resident_gpu_config(index_bytes: u64, workspace_bytes: u64) -> GpuConfig {
    let mut gpu = GpuConfig::default();
    gpu.arenas.set(ArenaKind::Weights, MIBArenas);
    gpu.arenas.set(ArenaKind::IndexSegments, index_bytes);
    gpu.arenas.set(ArenaKind::Workspace, workspace_bytes);
    gpu.arenas.set(ArenaKind::Staging, 4 * MIBArenas);
    gpu.arenas.set(ArenaKind::ParameterBlock, 64 * 1024);
    gpu.arenas.set(ArenaKind::MappedHost, 64 * 1024);
    gpu
}

#[cfg(test)]
#[path = "test/resident_gpu_config.rs"]
mod tests;
