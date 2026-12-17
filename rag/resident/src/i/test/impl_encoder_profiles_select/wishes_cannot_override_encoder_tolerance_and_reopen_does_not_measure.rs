use crate::a::batch::Batch;
use crate::a::calibration_status::CalibrationStatus;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::a::fingerprint::Fingerprint;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::precision::Precision;
use crate::a::d_type_d::DTypeD::F16;
use crate::a::d_type_d::DTypeD::F32;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::env::temp_dir;
use std::fs::remove_dir_all;
use std::ops::IndexMut;
use std::option::Option::None;
use std::path::Path;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::Relaxed;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

#[test]
fn wishes_cannot_override_encoder_tolerance_and_reopen_does_not_measure() {
    let model_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let model = Arc::new(ModelDescriptor::e5_small_default(&model_dir, F16));
    let dim = model.dimension;
    let fp = Fingerprint::detect("gpu", &model.model_id, "test", None);
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = temp_dir().join(format!("resident-encoder-profiles-{stamp}"));
    let measured = Arc::new(AtomicUsize::new(0));
    let half_calls = Arc::clone(&measured);
    let profiles = EncoderProfiles::new(dir.clone(), fp.clone(), Arc::clone(&model), true).unwrap();
    assert!(!dir.exists());
    profiles.activate(move |dtype, batch| {
        let mut row = vec![0.0; dim];
        row[0] = 1.0;
        if dtype == F16 {
            half_calls.fetch_add(1, Relaxed);
            row[1] = 0.1;
        }
        Ok(vec![row; batch.rows])
    }).unwrap();
    assert!(measured.load(Relaxed) > 0);
    let reopened = EncoderProfiles::new(dir.clone(), fp, model, true).unwrap();
    reopened.activate(|_, _| panic!("a usable record must not measure again")).unwrap();
    for wish in [Precision::FASTEST, Precision::new(73), Precision::MOST_PRECISE] {
        let (dtype, _, _, count) = reopened.select(wish).unwrap();
        assert_eq!((dtype, count), (F32, 1));
    }
    remove_dir_all(dir).unwrap();
}
