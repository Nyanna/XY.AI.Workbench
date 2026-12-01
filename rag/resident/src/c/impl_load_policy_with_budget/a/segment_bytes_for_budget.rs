use crate::a::mib_arenas::MIBArenas;
use std::cmp::Ord;

/// `available / 8`, clamped to [4 MiB, 256 MiB], rounded down to whole MiB.
pub(crate) fn segment_bytes_for_budget(available: u64) -> u64 {
    let clamped = (available / 8).clamp(MIN_SEGMENT_BYTES, MAX_SEGMENT_BYTES);
    clamped / MIBArenas * MIBArenas
}

pub(crate) const MAX_SEGMENT_BYTES: u64 = 256 * MIBArenas;

pub(crate) const MIN_SEGMENT_BYTES: u64 = 4 * MIBArenas;

#[cfg(test)]
#[path = "test/segment_bytes_for_budget.rs"]
mod tests;
