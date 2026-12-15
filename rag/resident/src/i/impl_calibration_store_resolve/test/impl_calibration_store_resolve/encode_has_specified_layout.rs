use crate::d::annotated::Annotated;
use crate::e::calibration_record::CalibrationRecord;
use crate::c::combination::Combination;
use crate::a::fingerprint::Fingerprint;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use crate::f::save_record::a::encode_record::encode_record::encode_record;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use std::convert::Into;

#[test]
fn encode_has_specified_layout() {
    let mut r = recordCalibration("1.0");
    r.fingerprint.execution = "cpu".into();
    r.fingerprint.model_revision = "revision-1".into();
    r.unstable = true;
    r.discarded
        .push(Annotated {
            combination: comb(&[("batch_size", "1"), ("tile_size", "16")]),
            reason: "non-finite deviation".into(),
        });
    r.pruned
        .push(Annotated {
            combination: comb(&[]),
            reason: "dominated".into(),
        });
    let text = encode_record(&r);
    let expected = format!(
        "# kalibrierung\nschema_version=1\nsubengine=cpu\ngpu_name=\ncompute_capability=\n\
         driver_version=\ncpu_features=avx2\nmodel_id=intfloat/multilingual-e5-small\n\
         engine_version=1.0\nexecution=cpu\nmodel_revision=revision-1\n\
         unstable=true\nprofile=0|batch_size=8\nprofile=1|batch_size=1\n\
         discarded=batch_size=1;tile_size=16|non-finite deviation\npruned=|dominated\n"
    );
    assert_eq!(text, expected);
}
