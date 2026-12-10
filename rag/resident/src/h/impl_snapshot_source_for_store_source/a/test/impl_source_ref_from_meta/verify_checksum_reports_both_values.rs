use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::a::impl_source_ref_from_meta::tests::src::src;
use crate::f::impl_entry_data_verify::a::verify_checksum::verify_checksum;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn verify_checksum_reports_both_values() {
    let v = [1u8, 2, 3];
    let s = src();
    let good = compute_checksum(&v, &s);
    assert_eq!(verify_checksum(&v, &s, good), Ok(()));
    let err = verify_checksum(&v, &s, good ^ 1).unwrap_err();
    assert_eq!(err.stored, good ^ 1);
    assert_eq!(err.computed, good);
    let text = err.to_string();
    assert!(text.contains(&format!("{:016x}", err.stored)));
    assert!(text.contains(&format!("{:016x}", err.computed)));
}
