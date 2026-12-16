use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::device_kind::DeviceKind;
use crate::a::float_batch::FloatBatch;
use crate::b::alloc_zeros::alloc_zeros;
use crate::c::check_operands::check_operands::check_operands;
use crate::c::trivial_result::trivial_result;
use crate::a::batch_kernel::BatchKernel::Add as BatchKernelAdd;
use crate::a::batch_kernel::BatchKernel::MatMul;
use crate::a::batch_kernel::BatchKernel::Mul as BatchKernelMul;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;
use crate::a::device_kind::DeviceKind::Cpu;
use std::iter::Iterator;
use std::ops::Add;
use std::ops::Mul;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl BatchCompute for CpuBatchCompute {
    fn kind(&self) -> DeviceKind {
        Cpu
    }

    fn run(
        &self,
        kernel: BatchKernel,
        inputs: &[&FloatBatch],
    ) -> Result<FloatBatch, ComputeError> {
        let shape = check_operands(kernel, inputs)?;
        if let Some(done) = trivial_result(kernel, inputs, shape)? {
            return Ok(done);
        }
        let a = inputs[0];
        let data = match kernel {
            MatMul => cpu_matmul(a, inputs[1])?,
            BatchKernelAdd => {
                a.data.iter().zip(&inputs[1].data).map(|(x, y)| x + y).collect()
            }
            BatchKernelMul => {
                a.data.iter().zip(&inputs[1].data).map(|(x, y)| x * y).collect()
            }
            SoftmaxLastDim => cpu_softmax(a)?,
        };
        Ok(FloatBatch {
            rows: shape.0,
            cols: shape.1,
            data,
        })
    }
}

fn cpu_matmul(a: &FloatBatch, b: &FloatBatch) -> Result<Vec<f32>, ComputeError> {
    let (k, n) = (a.cols, b.cols);
    let mut out = alloc_zeros(a.rows * n)?;
    for (a_row, out_row) in a.data.chunks_exact(k).zip(out.chunks_exact_mut(n)) {
        for (&av, b_row) in a_row.iter().zip(b.data.chunks_exact(n)) {
            for (o, &bv) in out_row.iter_mut().zip(b_row) {
                *o += av * bv;
            }
        }
    }
    Ok(out)
}

fn cpu_softmax(a: &FloatBatch) -> Result<Vec<f32>, ComputeError> {
    let mut out = alloc_zeros(a.data.len())?;
    for (row, out_row) in a.data.chunks_exact(a.cols).zip(out.chunks_exact_mut(a.cols)) {
        let max = row.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut sum = 0.0f32;
        for (o, &x) in out_row.iter_mut().zip(row) {
            *o = (x - max).exp();
            sum += *o;
        }
        for o in out_row.iter_mut() {
            *o /= sum;
        }
    }
    Ok(out)
}
