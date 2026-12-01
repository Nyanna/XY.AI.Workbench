use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_error::ShapeError;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum BenchError {
    InvalidConfig { what: String },
    CannotBuildUnique { what: &'static str },
    TooManyQueries { requested: usize, max: usize },
    Shape(ShapeError),
    Source(SourceErrorQuery),
    Compute(CpuComputeError),
    TopK(TopKError),
}
