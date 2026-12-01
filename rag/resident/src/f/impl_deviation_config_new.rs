use crate::d::bench_error::BenchError;
use crate::a::default_top_k::DEFAULT_TOP_K;
use crate::a::deviation_config::DeviationConfig;
use std::result::Result::Ok;
use std::result::Result;

impl DeviationConfig {
    pub(crate) fn new(max_deviation: f64) -> Result<Self, BenchError> {
        let cfg = DeviationConfig {
            max_deviation,
            top_k: DEFAULT_TOP_K,
            ratio_min: 0.5,
            ratio_max: 2.0,
        };
        cfg.validate()?;
        Ok(cfg)
    }
}
