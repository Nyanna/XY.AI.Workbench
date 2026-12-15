use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::batch_kernel::BatchKernel::Add;
use crate::a::batch_kernel::BatchKernel::MatMul;
use crate::a::batch_kernel::BatchKernel::Mul;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;
use crate::a::compute_error::ComputeError::Mismatch;
use crate::a::compute_error::ComputeError::Overflow;

/// Validates operands and returns the result shape.
pub(crate) fn check_operands(
    kernel: BatchKernel,
    inputs: &[&FloatBatch],
) -> Result<(usize, usize), ComputeError> {
    if inputs.len() != kernel.arity() {
        return Err(
            Mismatch(
                format!(
                    "{}: expected {} operands, got {}", kernel.name(), kernel.arity(),
                    inputs.len()
                ),
            ),
        );
    }
    let a = inputs[0];
    let shape = match kernel {
        MatMul => {
            let b = inputs[1];
            if a.cols != b.rows {
                return Err(
                    Mismatch(
                        format!(
                            "matmul: [{}, {}] x [{}, {}]", a.rows, a.cols, b.rows, b.cols
                        ),
                    ),
                );
            }
            (a.rows, b.cols)
        }
        Add | Mul => {
            let b = inputs[1];
            if (a.rows, a.cols) != (b.rows, b.cols) {
                return Err(
                    Mismatch(
                        format!(
                            "{}: [{}, {}] vs [{}, {}]", kernel.name(), a.rows, a.cols, b
                            .rows, b.cols
                        ),
                    ),
                );
            }
            (a.rows, a.cols)
        }
        SoftmaxLastDim => (a.rows, a.cols),
    };
    shape.0.checked_mul(shape.1).ok_or(Overflow)?;
    Ok(shape)
}
