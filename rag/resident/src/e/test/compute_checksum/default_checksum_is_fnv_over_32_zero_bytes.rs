use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;
#[cfg(test)]
use crate::e::compute_checksum::tests::reference_fnv::reference_fnv;
use std::default::Default;

#[test]
fn default_checksum_is_fnv_over_32_zero_bytes() {
    let expected = reference_fnv(&[0u8; 32]);
    assert_eq!(compute_checksum(&[], &SourceRef::default()), expected);
    assert_ne!(expected, 0);
}
