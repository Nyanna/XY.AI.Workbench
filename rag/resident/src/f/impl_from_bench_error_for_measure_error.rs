use crate::e::measure_error::MeasureError::Bench;
use crate::d::bench_error::BenchError;
use crate::e::measure_error::MeasureError;
use std::convert::From;

impl From<BenchError> for MeasureError {
    fn from(e: BenchError) -> Self {
        Bench(e)
    }
}
