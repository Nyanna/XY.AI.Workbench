use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::a::structure_guard::StructureGuard;
use crate::a::structure_lock::StructureLock;
use crate::g::table_swap::TableSwap;
use std::ops::Deref;
use std::time::Instant;

impl GpuManager {
    /// Idle and pressure eviction. `Eviction` removes the segments from table and map.
    pub(crate) fn evict_step(&self, now: Instant) -> EvictionOutcome {
        let inner = &*self.inner;
        let _structure = inner.services.structure_lock().lock();
        let eviction = inner.services.eviction();
        eviction.reclaim(inner.services.table_swap().min_reader_epoch());
        let outcome = eviction.tick(now);
        inner.after_eviction(&outcome);
        outcome
    }
}
