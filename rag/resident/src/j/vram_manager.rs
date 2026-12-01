use crate::b::arena_capacities::ArenaCapacities;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::i::phase_vram::PhaseVram;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

/// Manages the VRAM of one GPU: reserves the six arenas once and places model weights.
pub(crate) struct VramManager {
    pub(crate) ordinal: u32,
    pub(crate) backend: Arc<dyn GpuBackendBackend>,
    pub(crate) capacities: ArenaCapacities,
    pub(crate) headroom: u64,
    pub(crate) generations: u32,
    pub(crate) phase: Mutex<PhaseVram>,
    pub(crate) changed: Condvar,
}

#[cfg(test)]
#[path = "test/vram_manager.rs"]
mod tests;
