use crate::b::compute_checksum_parts::a::fnv1a64::Fnv1a64;

impl Fnv1a64 {
    pub(crate) fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }
}
