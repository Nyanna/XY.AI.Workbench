use crate::a::entry_id::EntryId;
use std::convert::From;
use std::iter::Iterator;

pub(crate) fn mix(id: EntryId, vector: &[u8], meta: &[u8]) -> u64 {
    let mut h = id.0 ^ 0xabc;
    for b in vector.iter().chain(meta) {
        h = h.wrapping_mul(31).wrapping_add(u64::from(*b));
    }
    h
}
