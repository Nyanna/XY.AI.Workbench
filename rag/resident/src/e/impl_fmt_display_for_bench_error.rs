use crate::d::bench_error::BenchError::CannotBuildUnique;
use crate::d::bench_error::BenchError::Compute;
use crate::d::bench_error::BenchError::InvalidConfig;
use crate::d::bench_error::BenchError::Shape;
use crate::d::bench_error::BenchError::Source;
use crate::d::bench_error::BenchError::TooManyQueries;
use crate::d::bench_error::BenchError::TopK;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::d::bench_error::BenchError;
use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_error::ShapeError;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::fmt;

impl Display for BenchError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidConfig { what } => write!(f, "invalid configuration: {what}"),
            CannotBuildUnique { what } => {
                write!(f, "cannot build unique {what}")
            }
            TooManyQueries { requested, max } => {
                write!(f, "too many queries: requested {requested}, maximum {max}")
            }
            Shape(e) => write!(f, "shape error: {e}"),
            Source(e) => write!(f, "source error: {e}"),
            Compute(e) => write!(f, "compute error: {e}"),
            TopK(e) => write!(f, "top-k error: {e}"),
        }
    }
}
