use crate::d::bench_error::BenchError;
use crate::c::top_k_error::TopKError;
use std::convert::From;
use crate::d::bench_error::BenchError::TopK;

impl From<TopKError> for BenchError {
    fn from(e: TopKError) -> Self {
        TopK(e)
    }
}
