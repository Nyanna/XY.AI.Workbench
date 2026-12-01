use crate::a::source_ref::SourceRef;
use crate::c::compute_checksum::compute_checksum;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::a::impl_source_ref_from_meta::tests::src::src;
use std::clone::Clone;
use std::ops::IndexMut;

#[test]
fn single_byte_changes_are_detected() {
    let v = vec![10u8, 20, 30, 40];
    let s = src();
    let base = compute_checksum(&v, &s);
    for i in 0..v.len() {
        for bit in 0..8 {
            let mut w = v.clone();
            w[i] ^= 1 << bit;
            assert_ne!(compute_checksum(&w, &s), base);
        }
    }
    for bit in 0..64 {
        let mut t = s.clone();
        t.char_start ^= 1 << bit;
        assert_ne!(compute_checksum(&v, &t), base);
        let mut t = s.clone();
        t.char_end ^= 1 << bit;
        assert_ne!(compute_checksum(&v, &t), base);
    }
    let t = SourceRef::new("docs/b.txt", 3, 99);
    assert_ne!(compute_checksum(&v, &t), base);
}
