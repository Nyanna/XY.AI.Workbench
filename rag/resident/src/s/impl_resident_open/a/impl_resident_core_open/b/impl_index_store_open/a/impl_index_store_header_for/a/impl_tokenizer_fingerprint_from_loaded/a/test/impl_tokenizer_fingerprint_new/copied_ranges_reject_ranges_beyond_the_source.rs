use crate::a::copied_ranges::CopiedRanges;
use crate::c::decode_error::DecodeError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::assert_data::assert_data;

#[test]
fn copied_ranges_reject_ranges_beyond_the_source() {
    let source = [0u8; 10];
    assert_data(CopiedRanges::copy(&source, vec![5..11]).map(|_| ()));
}
