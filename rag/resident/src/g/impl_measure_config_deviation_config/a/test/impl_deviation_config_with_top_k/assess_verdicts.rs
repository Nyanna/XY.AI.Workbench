use crate::c::assessment::Assessment;
use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::a::row_metrics::RowMetrics;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::f::assess::assess::assess;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn assess_verdicts() {
    let cfg = DeviationConfig::new(0.1).unwrap();
    let r = [1.0f32, 2.0, 3.0, 4.0];
    let ok = assess(&r, &r, 4, &cfg);
    assert_eq!(ok.validity.kind, ValidityKind::Valid);
    assert_eq!(ok.worst_deviation, Some(0.0));
    assert!(!ok.validity.text.is_empty());

    assert_eq!(assess(&r, &r[..2], 4, &cfg).validity.kind, ValidityKind::Degenerate);
    assert_eq!(assess(&r, &r, 0, &cfg).validity.kind, ValidityKind::Degenerate);
    assert_eq!(assess(&r, &r, 3, &cfg).validity.kind, ValidityKind::Degenerate);
    assert_eq!(assess(&[], &[], 4, &cfg).validity.kind, ValidityKind::Degenerate);

    let nan = [1.0f32, f32::NAN, 3.0, 4.0];
    let a = assess(&r, &nan, 4, &cfg);
    assert_eq!(a.validity.kind, ValidityKind::NonFinite);
    assert!(a.rows.is_empty() && a.worst_deviation.is_none());

    let constant = [2.0f32; 4];
    assert_eq!(assess(&r, &constant, 4, &cfg).validity.kind, ValidityKind::Degenerate);
    let scaled = [10.0f32, 20.0, 30.0, 40.0];
    assert_eq!(assess(&r, &scaled, 4, &cfg).validity.kind, ValidityKind::Degenerate);

    let swapped = [4.0f32, 3.0, 2.0, 1.0];
    let cfg1 = DeviationConfig::new(0.1).unwrap().with_top_k(1).unwrap();
    let bad = assess(&r, &swapped, 4, &cfg1);
    assert_eq!(bad.validity.kind, ValidityKind::ExceedsMax);
    assert_eq!(bad.rows.len(), 1);
    assert_eq!(bad.worst_deviation, Some(1.0));
}
