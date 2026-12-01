use crate::a::source_ref::SourceRef;
use crate::c::compute_checksum::compute_checksum;
#[cfg(test)]
use crate::c::compute_checksum::tests::reference_fnv::reference_fnv;
#[cfg(test)]
use crate::c::compute_checksum::tests::reference_input::reference_input;

#[test]
fn matches_reference_for_sample_input() {
    let v = [1u8, 2, 3, 250, 0, 7];
    let s = SourceRef::new("é/日本\0x", u64::MAX, 5);
    let expected = reference_fnv(&reference_input(&v, &s.target_file, s.char_start, s.char_end));
    assert_eq!(compute_checksum(&v, &s), expected);
}
