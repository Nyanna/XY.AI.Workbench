use crate::a::copied_ranges::CopiedRanges;
use crate::c::decode_error::DecodeError;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::assert_data::assert_data;

#[test]
fn copied_ranges_reject_ranges_beyond_the_source() {
    let source = [0u8; 10];
    assert_data(CopiedRanges::copy(&source, vec![5..11]).map(|_| ()));
}
