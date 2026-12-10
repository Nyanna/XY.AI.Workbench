use crate::a::dot_cpu::dotCpu;
use crate::a::isa::Isa;
#[cfg(target_arch = "x86_64")]
use super::a::dot_cpu_compute::dotCpuCompute;
#[cfg(target_arch = "aarch64")]
use super::a::dot_neon::dot_neon;
/// Dot product on `isa`; panics if `a.len() != b.len()`.
pub(crate) fn dot_with(isa: Isa, a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "dot: length mismatch");
    match isa {
        #[cfg(target_arch = "x86_64")]
        Isa::Avx2Fma => unsafe { dotCpuCompute(a, b) }
        #[cfg(target_arch = "aarch64")]
        Isa::Neon => unsafe { dot_neon(a, b) }
        Isa::Scalar => dotCpu(a, b),
    }
}
