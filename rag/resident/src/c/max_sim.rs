use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_source::ShapeSource;
use crate::b::max_sim_checked::max_sim_checked;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::shape_source::ShapeSource::Doc;
use crate::a::shape_source::ShapeSource::Query;
use crate::b::cpu_compute_error::CpuComputeError::InvalidDim;
use crate::b::cpu_compute_error::CpuComputeError::Shape;

pub(crate) fn max_sim(query: &[f32], doc: &[f32], dim: usize) -> Result<f32, CpuComputeError> {
    if dim == 0 {
        return Err(InvalidDim);
    }
    if query.len() % dim != 0 {
        return Err(Shape {
            what: Query(0),
            len: query.len(),
            dim,
        });
    }
    if doc.len() % dim != 0 {
        return Err(Shape {
            what: Doc,
            len: doc.len(),
            dim,
        });
    }
    Ok(max_sim_checked(query, doc, dim))
}

#[cfg(test)]
#[path = "test/max_sim.rs"]
mod tests;
