use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::vec::Vec;
use crate::a::update_kind::UpdateKind::Bind;
use crate::c::warning::Warning::BindRejected;
use crate::c::warning::Warning::UnmappedTarget;

impl UpdateQueue {
    pub(crate) fn apply_bind(
        update: &Update,
        dir: &ResidencyDirectory,
        map: &AddressMap,
        warnings: &mut Vec<Warning>,
    ) -> bool {
        let Update { entry, slot, stamp, .. } = *update;
        let Some(target) = map.get(slot.segment) else {
            warnings
                .push(UnmappedTarget {
                    entry,
                    slot,
                    kind: Bind,
                });
            return false;
        };
        if let Some(old) = dir.get(entry.entry) {
            if let Some(previous) = map.get(old.slot.segment) {
                let assignment = previous.assignment();
                if assignment.slot_of_entry(entry) == Some(old.slot.slot) {
                    let _ = assignment.unbind(old.slot.slot);
                }
            }
        }
        let assignment = target.assignment();
        if let Some(current) = assignment.slot_of_entry(entry) {
            let _ = assignment.unbind(current);
        }
        if assignment.bind(slot.slot, entry).is_err() {
            warnings
                .push(BindRejected {
                    entry,
                    slot,
                });
            return false;
        }
        dir.insert(entry.entry, slot, stamp);
        true
    }
}
