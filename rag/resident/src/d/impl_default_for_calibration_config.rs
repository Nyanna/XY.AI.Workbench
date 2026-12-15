use crate::c::calibration_config::CalibrationConfig;
use crate::a::dispersion::Dispersion;
use crate::a::estimator::Estimator;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::c::thread_count::thread_count;
use crate::c::tile_size::tile_size;
use std::default::Default;
use std::option::Option::Some;
use std::time::Duration;
use crate::a::dispersion::Dispersion::CoefficientOfVariation;
use crate::a::estimator::Estimator::Median;

impl Default for CalibrationConfig {
    fn default() -> Self {
        CalibrationConfig {
            max_deviation: 0.05,
            min_repeats: 3,
            time_window: Duration::from_millis(10),
            stability_threshold: 0.05,
            chunk_budget: Duration::from_millis(5),
            backoff: Duration::from_millis(5),
            dispersion: CoefficientOfVariation,
            estimator: Median,
            max_attempts: 40,
            max_duration: Some(Duration::from_secs(30)),
            total_budget: Some(Duration::from_secs(600)),
            dominance_margin: 0.10,
            separable_axes: vec![
                crate::c::batch_size_capability::batch_sizeCapability(), crate::c::tile_size::tile_size(), crate::c::thread_count::thread_count()
            ],
            full_product: false,
            seq_start: 16,
            seq_factor: 4,
        }
    }
}
