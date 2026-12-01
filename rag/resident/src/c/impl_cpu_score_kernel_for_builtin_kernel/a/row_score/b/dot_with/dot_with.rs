use crate::a::isa::Isa;
use crate::a::dot_cpu::dotCpu;
#[cfg(target_arch = "x86_64")]
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::dot_with::a::dot_cpu_compute::dotCpuCompute;
/// Dot product on `isa`; panics if `a.len() != b.len()`.
pub(crate) fn dot_with(isa: Isa, a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "dot: length mismatch");
    match isa {
        #[cfg(target_arch = "x86_64")]
        Isa::Avx2Fma => {
            unsafe {
                crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::dot_with::a::dot_cpu_compute::dotCpuCompute(
                    a,
                    b,
                )
            }
        }
        #[cfg(target_arch = "aarch64")]
        Isa::Neon => {
            unsafe {
                crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::dot_with::a::dot_cpu_compute_a::dotCpuComputeA(
                    a,
                    b,
                )
            }
        }
        Isa::Scalar => dotCpu(a, b),
    }
}
