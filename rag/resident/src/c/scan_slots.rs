use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_source::ShapeSource;
use crate::b::max_sim_checked::max_sim_checked;
use std::clone::Clone;
use std::iter::ExactSizeIterator;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::ops::Range;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::shape_source::ShapeSource::Query;
use crate::a::shape_source::ShapeSource::Slot;
use crate::b::cpu_compute_error::CpuComputeError::InvalidDim;
use crate::b::cpu_compute_error::CpuComputeError::RangeOutOfBounds;
use crate::b::cpu_compute_error::CpuComputeError::Shape;

pub(crate) fn scan_slots(
    queries: &[&[f32]],
    slots: &[Option<&[f32]>],
    range: Range<usize>,
    dim: usize,
) -> Result<Vec<f32>, CpuComputeError> {
    if dim == 0 {
        return Err(InvalidDim);
    }
    if range.start > range.end || range.end > slots.len() {
        return Err(RangeOutOfBounds {
            start: range.start,
            end: range.end,
            slots: slots.len(),
        });
    }
    for (i, q) in queries.iter().enumerate() {
        if q.len() % dim != 0 {
            return Err(Shape {
                what: Query(i),
                len: q.len(),
                dim,
            });
        }
    }
    let n = range.len();
    let mut out = vec![0.0f32; queries.len() * n];
    for slot in range.clone() {
        let doc: &[f32] = slots[slot].unwrap_or(&[]);
        if doc.len() % dim != 0 {
            return Err(Shape {
                what: Slot(slot),
                len: doc.len(),
                dim,
            });
        }
        for (qi, q) in queries.iter().enumerate() {
            out[qi * n + (slot - range.start)] = max_sim_checked(q, doc, dim);
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "test/scan_slots.rs"]
mod tests;
