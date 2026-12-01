use std::convert::From;
use std::iter::Iterator;

/// Continues an FNV-1a 64 hash from `state` over `bytes`.
pub(crate) fn fnv1a64_extend(state: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(state, |hash, &b| (hash ^ u64::from(b)).wrapping_mul(FNV_PRIME))
}

pub(crate) const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
