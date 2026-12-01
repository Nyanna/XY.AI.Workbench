use crate::b::arena_capacities::ArenaCapacities;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::i::phase_vram::PhaseVram;
use crate::j::vram_manager::VramManager;
use std::cmp::Ord;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

impl VramManager {
    pub(crate) fn new(
        ordinal: u32,
        backend: Arc<dyn GpuBackendBackend>,
        cfg: &GpuConfig,
    ) -> Arc<Self> {
        Arc::new(VramManager {
            ordinal,
            backend,
            capacities: cfg.arenas,
            headroom: cfg.headroom,
            generations: cfg.generations.max(1),
            phase: Mutex::new(PhaseVram::Idle),
            changed: Condvar::new(),
        })
    }
}
