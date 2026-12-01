use crate::d::bench_error::BenchError;
use crate::a::shape_error::ShapeError;
use std::convert::From;

impl From<ShapeError> for BenchError {
    fn from(e: ShapeError) -> Self {
        BenchError::Shape(e)
    }
}
