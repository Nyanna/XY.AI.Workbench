use crate::d::bench_error::BenchError;
use crate::e::measure_error::MeasureError;
use std::convert::From;
use crate::e::measure_error::MeasureError::Bench;

impl From<BenchError> for MeasureError {
    fn from(e: BenchError) -> Self {
        Bench(e)
    }
}
