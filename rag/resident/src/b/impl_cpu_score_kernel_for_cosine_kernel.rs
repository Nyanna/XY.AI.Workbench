use crate::a::cosine_kernel::CosineKernel;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::dot_cpu::dotCpu;
use std::iter::Iterator;

impl CpuScoreKernel for CosineKernel {
    fn score(&self, query: &[f32], rows: &[f32], dim: usize, out: &mut [f32]) {
        for (row, slot) in rows.chunks_exact(dim).zip(out) {
            *slot = if self.wide {
                let norm = (
                    dot_compensated(query, query).sqrt(),
                    dot_compensated(row, row).sqrt(),
                );
                if norm.0 == 0.0 || norm.1 == 0.0 {
                    0.0
                } else {
                    dot_compensated(query, row) / (norm.0 * norm.1)
                }
            } else {
                let norm = (dotCpu(query, query).sqrt(), dotCpu(row, row).sqrt());
                if norm.0 == 0.0 || norm.1 == 0.0 {
                    0.0
                } else {
                    dotCpu(query, row) / (norm.0 * norm.1)
                }
            };
        }
    }
}

fn dot_compensated(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = 0.0;
    let mut correction = 0.0;
    for (&x, &y) in a.iter().zip(b) {
        let partial = x * y - correction;
        let next = sum + partial;
        correction = (next - sum) - partial;
        sum = next;
    }
    sum
}
