use crate::a::load_policy::LoadPolicy;
use std::default::Default;

#[test]
fn with_density_clamps_and_ignores_non_finite() {
    let p = LoadPolicy::default();
    assert_eq!(p.with_density(0.5).density_threshold(), 0.5);
    assert_eq!(p.with_density(7.0).density_threshold(), 1.0);
    assert_eq!(p.with_density(- 3.0).density_threshold(), 0.0);
    assert_eq!(p.with_density(f64::NAN).density_threshold(), 0.12);
    assert_eq!(p.with_density(f64::INFINITY).density_threshold(), 0.12);
    assert_eq!(p.with_density(f64::NEG_INFINITY).density_threshold(), 0.12);
}
