use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::c::combination::Combination;
use crate::a::fingerprint::Fingerprint;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::cfg_calibration::cfgCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::decode_record::decode_record;
use crate::f::save_record::a::encode_record::encode_record::encode_record;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use std::convert::Into;

#[test]
fn roundtrip_with_special_characters() {
    let mut r = recordCalibration("v|1;2=3%4\n\r5");
    r.fingerprint.gpu_name = "GTX 1660 | SUPER = é".into();
    r.unstable = true;
    r.profiles = vec![
        PrecisionProfile { position : Precision::FASTEST, config : cfgCalibration(&
        [("a|b", "c;d"), ("e=f", "g%h")]), }, PrecisionProfile { position :
        Precision::new(85), config : cfgCalibration(& []) }, PrecisionProfile { position
        : Precision::MOST_PRECISE, config : cfgCalibration(& [("x", "")]) },
    ];
    r.discarded
        .push(Annotated {
            combination: comb(&[("k|", "v;")]),
            reason: "failed: a|b=c\nd".into(),
        });
    r.pruned
        .push(Annotated {
            combination: comb(&[]),
            reason: "dominated".into(),
        });
    let text = encode_record(&r);
    let back = decode_record(&text).expect("decodes");
    assert_eq!(back, r);
    assert_eq!(encode_record(& back), text);
}
