use crate::a::fnv_offset::FNV_OFFSET;
use crate::b::compute_checksum_parts::a::fnv1a64::Fnv1a64;

impl Fnv1a64 {
    pub(crate) fn new() -> Self {
        Fnv1a64(FNV_OFFSET)
    }
}
