use crate::b::builtin_kernel::BuiltinKernel;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::isa::Isa;
use crate::a::metric::Metric;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::row_score::row_score;
use std::iter::Iterator;
use std::option::Option::Some;

impl CpuScoreKernel for BuiltinKernel {
    fn score(&self, query: &[f32], rows: &[f32], dim: usize, out: &mut [f32]) {
        for (i, slot) in out.iter_mut().enumerate() {
            let row = i
                .checked_mul(dim)
                .and_then(|start| {
                    start.checked_add(dim).and_then(|end| rows.get(start..end))
                });
            *slot = match row {
                Some(row) if row.len() == query.len() => {
                    row_score(self.isa, self.metric, query, row)
                }
                _ => f32::NAN,
            };
        }
    }
}
