use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
use std::iter::Iterator;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn items(ids: &[u64], removed: &[u64]) -> Vec<(EntryId, Option<Stamp>)> {
    ids.iter()
        .map(|&n| (idDevice(n), (!removed.contains(&n)).then_some(Stamp(n + 1))))
        .collect()
}
