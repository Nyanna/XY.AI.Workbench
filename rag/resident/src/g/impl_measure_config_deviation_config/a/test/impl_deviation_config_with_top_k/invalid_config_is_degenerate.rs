use crate::c::assessment::Assessment;
use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::f::assess::assess::assess;

#[test]
fn invalid_config_is_degenerate() {
    assert!(DeviationConfig::new(f64::NAN).is_err());
    assert!(DeviationConfig::new(-1.0).is_err());
    assert!(DeviationConfig::new(0.1).unwrap().with_ratio_range(2.0, 1.0).is_err());
    assert!(DeviationConfig::new(0.1).unwrap().with_top_k(0).is_err());
    let mut cfg = DeviationConfig::new(0.1).unwrap();
    cfg.top_k = 0;
    let r = [1.0f32, 2.0, 3.0];
    let a = assess(&r, &r, 3, &cfg);
    assert_eq!(a.validity.kind, ValidityKind::Degenerate);
    assert_eq!(a.validity.text, "invalid configuration");
}
