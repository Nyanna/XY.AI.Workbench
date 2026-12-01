use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn u16_bytes(v: &[u16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
