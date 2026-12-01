use crate::a::isa::Isa;
use crate::a::sq_dist_cpu::sq_distCpu;
#[cfg(target_arch = "x86_64")]
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::sq_dist_with::a::sq_dist_cpu_compute::sq_distCpuCompute;
/// Squared Euclidean distance on `isa`; panics if `a.len() != b.len()`.
pub(crate) fn sq_dist_with(isa: Isa, a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "sq_dist: length mismatch");
    match isa {
        #[cfg(target_arch = "x86_64")]
        Isa::Avx2Fma => {
            unsafe {
                crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::sq_dist_with::a::sq_dist_cpu_compute::sq_distCpuCompute(
                    a,
                    b,
                )
            }
        }
        #[cfg(target_arch = "aarch64")]
        Isa::Neon => {
            unsafe {
                crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::sq_dist_with::a::sq_dist_cpu_compute_a::sq_distCpuComputeA(
                    a,
                    b,
                )
            }
        }
        Isa::Scalar => sq_distCpu(a, b),
    }
}
