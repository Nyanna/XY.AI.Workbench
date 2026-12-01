use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::time::Duration;
use std::vec::Vec;

impl Reconciler {
    /// Acknowledges the signal, then compares the resident entries with the index.
    /// `None` if the index no longer exists.
    pub(crate) fn reconcile(&mut self, dir: &ResidencyDirectory) -> Option<Reconciliation> {
        let index = self.index.upgrade()?;
        if let Some(stamp) = self.observer.wait_newer(Some(Duration::ZERO)) {
            self.seen = self.seen.max(stamp);
        }
        let watermark = self.seen;
        let mut removed = Vec::new();
        let mut reload = Vec::new();
        let mut current = 0;
        for (id, resident) in dir.iter() {
            match index.stamp(id) {
                None => removed.push(id),
                Some(stamp) if stamp != resident.stamp => reload.push(id),
                Some(_) => current += 1,
            }
        }
        let clean = removed.is_empty() && reload.is_empty();
        Some(Reconciliation {
            removed,
            reload,
            current,
            watermark,
            clean,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_reconciler_reconcile.rs"]
mod tests;
