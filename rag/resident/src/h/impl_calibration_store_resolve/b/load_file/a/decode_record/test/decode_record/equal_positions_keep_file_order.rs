use crate::e::calibration_record::CalibrationRecord;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::decode_record::decode_record;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn equal_positions_keep_file_order() {
    let r = decode_record("profile=0.5|a=1\nprofile=0.2|a=2\nprofile=0.5|a=3\n")
        .unwrap();
    let a: Vec<&str> = r
        .profiles
        .iter()
        .map(|p| p.config.values().next().unwrap().as_str())
        .collect();
    assert_eq!(a, vec!["2", "1", "3"]);
}
