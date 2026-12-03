use crate::o::kernel_slot::KernelSlot;
use std::iter::Iterator;
use std::ops::Range;
use std::vec::Vec;

/// Maximal ranges of consecutive slots whose device addresses follow each other, so that one
/// kernel launch can write each range.
pub(crate) fn kernel_runs(slots: &[KernelSlot]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (i, slot) in slots.iter().enumerate() {
        let follows = i > 0 && {
            let previous = &slots[i - 1].placement.reservation;
            let len = previous.target.end - previous.target.start;
            previous.addr.0 + len == slot.placement.reservation.addr.0
        };
        match runs.last_mut() {
            Some(run) if follows => run.end = i + 1,
            _ => runs.push(i..i + 1),
        }
    }
    runs
}
