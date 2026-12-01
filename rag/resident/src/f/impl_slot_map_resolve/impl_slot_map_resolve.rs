use crate::a::addr::Addr;
use crate::a::entry_id::EntryId;
use crate::b::kernel_hit::KernelHit;
use crate::e::slot_map::SlotMap;
use std::option::Option;

impl SlotMap {
    pub(crate) fn resolve(&self, hit: KernelHit) -> Option<(EntryId, f32)> {
        self.entry_of(hit.addr).map(|e| (e, hit.score))
    }
}

#[cfg(test)]
#[path = "test/impl_slot_map_resolve.rs"]
mod tests;
