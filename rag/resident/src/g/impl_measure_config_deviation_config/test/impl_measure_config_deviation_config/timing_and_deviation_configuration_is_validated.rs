use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use std::result::Result::Err;

#[test]
fn timing_and_deviation_configuration_is_validated() {
    assert!(MeasureConfig::new(0.1).validate_timing().is_ok());
    let mut cfg = MeasureConfig::new(0.1);
    cfg.window_ns = 0;
    assert!(matches!(cfg.validate_timing(), Err(MeasureError::Config(_))));
    let mut cfg = MeasureConfig::new(0.1);
    cfg.chunk_budget_ns = 0;
    assert!(matches!(cfg.validate_timing(), Err(MeasureError::Config(_))));
    assert!(MeasureConfig::new(0.1).deviation_config().is_ok());
    for bad in [f64::NAN, -0.5] {
        assert!(
            matches!(MeasureConfig::new(bad).deviation_config(),
            Err(MeasureError::Bench(BenchError::InvalidConfig { .. })))
        );
    }
    let mut cfg = MeasureConfig::new(0.1);
    cfg.top_k = 0;
    assert!(matches!(cfg.deviation_config(), Err(MeasureError::Bench(_))));
}
