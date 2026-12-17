use crate::a::cpu_score_kernel::CpuScoreKernel;

pub(crate) fn score_cpu_row(kernel: &dyn CpuScoreKernel, query: &[f32], row: &[f32]) -> f32 {
    let mut out = [0.0];
    kernel.score(query, row, query.len(), &mut out);
    out[0]
}
