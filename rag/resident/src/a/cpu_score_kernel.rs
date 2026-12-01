use std::marker::Send;
use std::marker::Sync;

/// Score kernel on host memory.
pub(crate) trait CpuScoreKernel: Send + Sync {
    /// `rows`: n*dim contiguous f32 values; `out.len() == n`; f32 accumulation.
    fn score(&self, query: &[f32], rows: &[f32], dim: usize, out: &mut [f32]);
}
