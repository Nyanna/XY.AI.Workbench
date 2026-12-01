use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::decode_record::decode_record;

#[test]
fn decode_without_known_keys_is_none() {
    assert!(decode_record("").is_none());
    assert!(decode_record("# kalibrierung\nfoo=bar\njust text\n").is_none());
    assert!(decode_record("unstable=true\n").is_some());
}
