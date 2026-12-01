use crate::a::cpu_score_kernel::CpuScoreKernel;
use std::vec::Vec;

pub(crate) fn run_kernel(
    kernel: &dyn CpuScoreKernel,
    query: &[f32],
    rows: &[f32],
    dim: usize,
) -> Vec<f32> {
    let n = if dim == 0 { 3 } else { rows.len() / dim };
    let mut out = vec![f32::MIN; n];
    kernel.score(query, rows, dim, &mut out);
    out
}
