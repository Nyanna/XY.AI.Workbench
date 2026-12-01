use crate::d::bench_error::BenchError;
use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_error::ShapeError;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::fmt;

impl fmt::Display for BenchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BenchError::InvalidConfig { what } => write!(f, "invalid configuration: {what}"),
            BenchError::CannotBuildUnique { what } => {
                write!(f, "cannot build unique {what}")
            }
            BenchError::TooManyQueries { requested, max } => {
                write!(f, "too many queries: requested {requested}, maximum {max}")
            }
            BenchError::Shape(e) => write!(f, "shape error: {e}"),
            BenchError::Source(e) => write!(f, "source error: {e}"),
            BenchError::Compute(e) => write!(f, "compute error: {e}"),
            BenchError::TopK(e) => write!(f, "top-k error: {e}"),
        }
    }
}
