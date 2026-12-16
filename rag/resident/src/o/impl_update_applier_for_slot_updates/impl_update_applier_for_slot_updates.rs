use crate::g::address_map::AddressMap;
use crate::a::entry_id::EntryId;
use crate::l::inner_state::InnerState;
use crate::h::mapping_store::MappingStore;
use crate::d::residency_directory::ResidencyDirectory;
use crate::m::slot_updates::SlotUpdates;
use crate::a::stamp::Stamp;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
use crate::a::lock::lock;
use log::warn;
use std::mem::take;
use std::ops::DerefMut;

impl UpdateApplier for SlotUpdates {
    fn apply(&mut self, residency: &ResidencyDirectory) -> UpdateOutcome {
        let candidates = take(&mut *lock(&self.inner.mirror_candidates));
        for (id, stamp) in candidates {
            self.inner.consider_mirror(residency, id, stamp);
        }
        let map = self.store.current();
        let applied = self.updates.apply(residency, &map);
        for warning in self.updates.take_warnings() {
            warn!(target : "update_queue", "{warning:?}");
        }
        UpdateOutcome { applied }
    }

    fn depth(&self) -> usize {
        self.updates.depth()
    }

    fn is_pending(&self, entry: EntryId) -> bool {
        self.updates.contains(entry)
    }
}
