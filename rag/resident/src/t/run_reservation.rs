use crate::c::reservation::Reservation;
use crate::o::kernel_slot::KernelSlot;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

/// Write target spanning a run of address-consecutive kernel slots; `None` for an empty run.
pub(crate) fn run_reservation(run: &[KernelSlot]) -> Option<Reservation> {
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return None;
    };
    let first = &first.placement.reservation;
    Some(Reservation {
        slot: first.slot,
        entry: first.entry,
        tokens: run.len() as u32,
        centroid: None,
        addr: first.addr,
        target: first.target.start..last.placement.reservation.target.end,
        writer_id: first.writer_id,
    })
}
