use crate::a::fnv_offset::FNV_OFFSET;
use crate::a::fnv1a64_extend::fnv1a64_extend;

/// Fast non-cryptographic 64-bit hash (FNV-1a; `HashAlgorithm::Fast64`, `HASH_VERSION`).
/// Changing the algorithm requires bumping `HASH_VERSION`.
pub(crate) fn content_hash(bytes: &[u8]) -> u64 {
    fnv1a64_extend(FNV_OFFSET, bytes)
}

#[cfg(test)]
#[path = "test/content_hash.rs"]
mod tests;
