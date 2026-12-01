use crate::a::source_ref::SourceRef;
use crate::c::compute_checksum::compute_checksum;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::a::impl_source_ref_from_meta::tests::src::src;

#[test]
fn parts_equal_struct_variant() {
    let v = [9u8; 13];
    let s = src();
    assert_eq!(
        compute_checksum(&v, &s),
        compute_checksum_parts(&v, &s.target_file, s.char_start, s.char_end)
    );
}
