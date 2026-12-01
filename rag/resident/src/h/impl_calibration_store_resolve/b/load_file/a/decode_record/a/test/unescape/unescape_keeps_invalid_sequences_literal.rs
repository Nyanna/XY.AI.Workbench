use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::a::unescape::unescape;

#[test]
fn unescape_keeps_invalid_sequences_literal() {
    assert_eq!(unescape("%41"), "A");
    assert_eq!(unescape("%7c"), "|");
    assert_eq!(unescape("100%"), "100%");
    assert_eq!(unescape("%4"), "%4");
    assert_eq!(unescape("%zz1"), "%zz1");
}
