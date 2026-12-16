use crate::d::bench_error::BenchError;
use crate::c::top_k_error::TopKError;
use crate::d::bench_error::BenchError::TopK;
use std::convert::From;

impl From<TopKError> for BenchError {
    fn from(e: TopKError) -> Self {
        TopK(e)
    }
}
