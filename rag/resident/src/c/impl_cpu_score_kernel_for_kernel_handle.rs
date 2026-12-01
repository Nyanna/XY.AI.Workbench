use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::b::kernel_handle::KernelHandle;

impl CpuScoreKernel for KernelHandle {
    fn score(&self, query: &[f32], rows: &[f32], dim: usize, out: &mut [f32]) {
        self.0.score(query, rows, dim, out);
    }
}
