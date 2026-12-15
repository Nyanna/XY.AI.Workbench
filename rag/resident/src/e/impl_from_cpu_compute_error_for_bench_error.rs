use crate::d::bench_error::BenchError;
use crate::b::cpu_compute_error::CpuComputeError;
use std::convert::From;
use crate::d::bench_error::BenchError::Compute;

impl From<CpuComputeError> for BenchError {
    fn from(e: CpuComputeError) -> Self {
        Compute(e)
    }
}
