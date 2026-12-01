use crate::b::binding::Binding;
use crate::a::entry_id::EntryId;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::b::region_handle::RegionHandle;
use crate::a::stamp::Stamp;
use std::iter::Iterator;
use std::ops::Add;
use std::ops::Index;
use std::option::Option;
use std::vec::Vec;

/// `offsets` are relative to the region start; `stamps` run parallel to `entries`.
pub(crate) fn build_segment(
    region: RegionHandle,
    entries: Vec<EntryId>,
    stamps: &[Option<Stamp>],
    offsets: &[u64],
    end: u64,
) -> LoadedSegmentDeviceTransfer {
    let base = region.offset();
    let mut bounds: Vec<u64> = offsets.iter().map(|off| base + off).collect();
    bounds.push(base + end);
    let bindings = stamps
        .iter()
        .enumerate()
        .filter_map(|(slot, stamp)| {
            stamp
                .map(|stamp| Binding {
                    entry: entries[slot],
                    slot,
                    stamp,
                })
        })
        .collect();
    LoadedSegmentDeviceTransfer {
        region,
        entries,
        bounds,
        bindings,
    }
}
