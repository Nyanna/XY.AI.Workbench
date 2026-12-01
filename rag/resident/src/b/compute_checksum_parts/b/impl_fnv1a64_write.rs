use crate::b::compute_checksum_parts::a::fnv1a64::Fnv1a64;
use crate::a::fnv1a64_extend::fnv1a64_extend;

impl Fnv1a64 {
    pub(crate) fn write(&mut self, bytes: &[u8]) {
        self.0 = fnv1a64_extend(self.0, bytes);
    }
}
