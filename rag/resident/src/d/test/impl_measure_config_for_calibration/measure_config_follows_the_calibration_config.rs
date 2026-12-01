use crate::c::calibration_config::CalibrationConfig;
use crate::a::default_top_k::DEFAULT_TOP_K;
use crate::a::measure_config::MeasureConfig;
use std::default::Default;
use std::time::Duration;

#[test]
fn measure_config_follows_the_calibration_config() {
    let config = CalibrationConfig {
        time_window: Duration::from_millis(20),
        chunk_budget: Duration::from_millis(3),
        max_deviation: 0.125,
        ..CalibrationConfig::default()
    };
    let measure = MeasureConfig::for_calibration(&config);
    assert_eq!(measure.window_ns, 20_000_000);
    assert_eq!(measure.chunk_budget_ns, 3_000_000);
    assert_eq!(measure.max_deviation, 0.125);
    assert_eq!(measure.top_k, DEFAULT_TOP_K);
}
