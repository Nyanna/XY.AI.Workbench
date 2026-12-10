use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::c::combination::Combination;
use crate::a::fingerprint::Fingerprint;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::decode_record::decode_record;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

#[test]
fn decode_is_lenient() {
    let text = "# comment\n\ngarbage line\nunknown=1\nschema_version=1\nschema_version=2\n\
                subengine=cpu\nmodel_id=a%2Fb\n\
                profile=0.9|operands=fp32\nprofile=0.1|operands=int8\nprofile=nopipe\n\
                profile=NaN|a=b\nprofile=inf|a=b\nprofile=1.5|a=b\nprofile=-0.1|a=b\n\
                profile=0.5|novalue\nprofile=abc|a=b\nprofile=0.5|a=b;\n\
                discarded=bad\ndiscarded=batch=1|failed%3D x\npruned=|dominated\npruned=a|x\n";
    let r = decode_record(text).unwrap();
    assert_eq!(r.fingerprint.schema_version, 2);
    assert_eq!(r.fingerprint.model_id, "a/b");
    assert_eq!(r.fingerprint.engine_version, "");
    assert!(! r.unstable);
    let positions: Vec<Option<Precision>> = r
        .profiles
        .iter()
        .map(|p| Some(p.position))
        .collect();
    assert_eq!(
        positions, vec![Precision::from_fraction(0.1), Precision::from_fraction(0.9)]
    );
    assert_eq!(r.discarded.len(), 1);
    assert_eq!(r.discarded[0].combination, comb(& [("batch", "1")]));
    assert_eq!(r.discarded[0].reason, "failed= x");
    assert_eq!(r.pruned.len(), 1);
    assert_eq!(r.pruned[0].combination, comb(& []));
}
