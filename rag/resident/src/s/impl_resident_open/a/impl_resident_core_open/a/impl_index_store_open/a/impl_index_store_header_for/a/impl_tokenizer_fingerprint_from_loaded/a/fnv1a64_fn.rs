use crate::a::fnv_offset::FNV_OFFSET;
use crate::a::fnv1a64_extend::fnv1a64_extend;

pub(crate) fn fnv1a64(bytes: &[u8]) -> u64 {
    fnv1a64_extend(FNV_OFFSET, bytes)
}

#[cfg(test)]
#[path = "test/fnv1a64_fn.rs"]
mod tests;
