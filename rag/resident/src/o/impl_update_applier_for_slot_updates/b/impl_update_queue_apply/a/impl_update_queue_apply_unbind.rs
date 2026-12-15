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
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;
use crate::a::update_kind::UpdateKind::Unbind;
use crate::c::warning::Warning::UnmappedTarget;

impl UpdateQueue {
    pub(crate) fn apply_unbind(
        update: &Update,
        dir: &ResidencyDirectory,
        map: &AddressMap,
        warnings: &mut Vec<Warning>,
    ) {
        let Update { entry, slot, .. } = *update;
        dir.remove(entry.entry);
        match map.get(slot.segment) {
            None => {
                warnings
                    .push(UnmappedTarget {
                        entry,
                        slot,
                        kind: Unbind,
                    })
            }
            Some(segment) => {
                let assignment = segment.assignment();
                if assignment.slot_of_entry(entry) == Some(slot.slot) {
                    let _ = assignment.unbind(slot.slot);
                }
            }
        }
    }
}
