use std::mem::size_of;
use crate::a::adapter_error::AdapterError;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::a::lib_tensor::LibTensor;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::b::backend_batch::backendBatch;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;

impl GpuBatchCompute {
    pub(crate) fn exec(
            &self,
            kernel: BatchKernel,
            inputs: &[&FloatBatch],
            (rows, cols): (usize, usize),
        ) -> Result<FloatBatch, ComputeError> {
            let tensors = inputs
                .iter()
                .map(|b| self.upload(b))
                .collect::<Result<Vec<_>, _>>()?;
            let entry = self.source.get(kernel.name())?;
            let mut outputs = (entry.run)(&tensors)?;
            if outputs.len() != 1 {
                return Err(
                    backendBatch(
                        format!(
                            "{}: expected 1 result, got {}", kernel.name(), outputs.len()
                        ),
                    ),
                );
            }
            let out = outputs.remove(0);
            if out.dims() != [rows, cols] {
                return Err(
                    backendBatch(
                        format!(
                            "{}: result shape {:?}, expected [{rows}, {cols}]", kernel
                            .name(), out.dims()
                        ),
                    ),
                );
            }
            let bytes = out.to_host_bytes()?;
            let size = size_of::<f32>();
            if bytes.len() % size != 0 || bytes.len() / size != rows * cols {
                return Err(
                    backendBatch(
                        format!(
                            "{}: result holds {} bytes, expected {} f32 values", kernel
                            .name(), bytes.len(), rows * cols
                        ),
                    ),
                );
            }
            let data = bytes
                .chunks_exact(size)
                .map(|c| f32::from_ne_bytes([c[0], c[1], c[2], c[3]]))
                .collect();
            FloatBatch::new(rows, cols, data)
        }
}
