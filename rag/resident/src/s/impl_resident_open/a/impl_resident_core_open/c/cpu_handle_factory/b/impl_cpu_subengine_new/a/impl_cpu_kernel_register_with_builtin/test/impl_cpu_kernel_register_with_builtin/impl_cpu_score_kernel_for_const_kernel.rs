#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::const_kernel::ConstKernel;
use crate::a::cpu_score_kernel::CpuScoreKernel;

impl CpuScoreKernel for ConstKernel {
    fn score(&self, _query: &[f32], _rows: &[f32], _dim: usize, out: &mut [f32]) {
        out.fill(self.0);
    }
}
