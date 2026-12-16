use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use crate::b::alloc_zeros::alloc_zeros;
use crate::a::batch_kernel::BatchKernel::MatMul;
use crate::a::compute_error::ComputeError::Overflow;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Result for empty outputs and for `MatMul` with an empty inner dimension.
pub(crate) fn trivial_result(
    kernel: BatchKernel,
    inputs: &[&FloatBatch],
    (rows, cols): (usize, usize),
) -> Result<Option<FloatBatch>, ComputeError> {
    let len = rows.checked_mul(cols).ok_or(Overflow)?;
    if len == 0 {
        return Ok(
            Some(FloatBatch {
                rows,
                cols,
                data: Vec::new(),
            }),
        );
    }
    if kernel == MatMul && inputs[0].cols == 0 {
        return Ok(
            Some(FloatBatch {
                rows,
                cols,
                data: alloc_zeros(len)?,
            }),
        );
    }
    Ok(None)
}
