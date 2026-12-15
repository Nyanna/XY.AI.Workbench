use crate::g::address_map::AddressMap;
use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
use std::cmp::PartialEq;
use std::iter::Extend;
use std::iter::Iterator;
use std::ops::DerefMut;
use std::vec::Vec;
use crate::a::update_kind::UpdateKind::Bind;
use crate::a::update_kind::UpdateKind::Unbind;
use std::mem::take;

impl UpdateQueue {
    /// Applies all pending updates, unbinds first, then binds, each ascending by entry id.
    /// Returns the number of applied updates.
    pub(crate) fn apply(&self, dir: &ResidencyDirectory, map: &AddressMap) -> usize {
        let batch = take(&mut *self.lock_pending());
        if batch.is_empty() {
            return 0;
        }
        let mut warnings = Vec::new();
        let mut applied = 0;
        for update in batch.values().filter(|u| u.kind == Unbind) {
            Self::apply_unbind(update, dir, map, &mut warnings);
            applied += 1;
        }
        for update in batch.values().filter(|u| u.kind == Bind) {
            if Self::apply_bind(update, dir, map, &mut warnings) {
                applied += 1;
            }
        }
        if !warnings.is_empty() {
            self.lock_warnings().extend(warnings);
        }
        applied
    }
}
