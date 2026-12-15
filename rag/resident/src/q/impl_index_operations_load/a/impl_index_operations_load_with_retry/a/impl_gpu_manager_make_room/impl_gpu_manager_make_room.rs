use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::a::structure_guard::StructureGuard;
use crate::a::structure_lock::StructureLock;
use crate::g::table_swap::TableSwap;
use crate::a::tier_eviction::TierEviction;
use std::ops::Deref;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::tier_eviction::TierEviction::Vram;

impl GpuManager {
    /// Evicts until `need` bytes fit; `Err(Exhausted)` changes nothing.
    pub(crate) fn make_room(&self, need: u64) -> Result<EvictionOutcome, EvictionError> {
        let inner = &*self.inner;
        let _structure = inner.services.structure_lock().lock();
        let eviction = inner.services.eviction();
        let swap = inner.services.table_swap();
        eviction.reclaim(swap.min_reader_epoch());
        let outcome = eviction.make_room(Vram, need)?;
        inner.after_eviction(&outcome);
        eviction.reclaim(swap.min_reader_epoch());
        Ok(outcome)
    }
}
