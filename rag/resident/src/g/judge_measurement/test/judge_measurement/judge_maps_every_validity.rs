use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::a::reference_cache::ReferenceCache;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::c::workload::Workload;
use crate::g::judge_measurement::judge_measurement::judgeMeasurement;
use crate::g::judge_measurement::judge_measurement::tests::small_workload::small_workload;
use std::clone::Clone;
use std::default::Default;
use std::ops::Fn;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use crate::c::deviation_outcome::DeviationOutcome::Incompatible;
use crate::c::deviation_outcome::DeviationOutcome::Measured;

#[test]
fn judge_maps_every_validity() {
    let workload = small_workload();
    let cache = ReferenceCache::default();
    let cfg = DeviationConfig::new(1e-3).unwrap();
    let reference = workload.reference_scores(2).unwrap();
    match judgeMeasurement(&workload, &cache, &cfg, 2, Ok(&reference)).unwrap() {
        Measured { deviation, validity } => {
            assert_eq!(deviation, 0.0);
            assert_eq!(validity.kind, ValidityKind::Valid);
        }
        other => panic!("unexpected {other:?}"),
    }
    let kind_of = |candidate: Result<&[f32], String>| match judgeMeasurement(
            &workload,
            &cache,
            &cfg,
            2,
            candidate,
        )
        .unwrap()
    {
        Incompatible { validity } => {
            assert!(! validity.text.is_empty());
            validity.kind
        }
        other => panic!("unexpected {other:?}"),
    };
    let mut reversed = reference.clone();
    reversed.reverse();
    assert_eq!(kind_of(Ok(& reversed)), ValidityKind::ExceedsMax);
    let mut nan = reference.clone();
    nan[3] = f32::NAN;
    assert_eq!(kind_of(Ok(& nan)), ValidityKind::NonFinite);
    assert_eq!(kind_of(Ok(& reference[..5])), ValidityKind::Degenerate);
    assert_eq!(kind_of(Err("launch failed".to_string())), ValidityKind::ExecutionFailed);
}
