use std::vec::Vec;

pub(crate) fn sortedCapability(mut v: Vec<u64>) -> Vec<u64> {
    v.sort_unstable();
    v
}
