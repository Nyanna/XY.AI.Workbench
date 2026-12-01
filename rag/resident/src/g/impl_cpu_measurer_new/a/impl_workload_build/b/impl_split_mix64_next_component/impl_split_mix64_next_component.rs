use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::split_mix64::SplitMix64;

impl SplitMix64 {
    pub(crate) fn next_component(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32 / 16_777_216.0) * 2.0 - 1.0
    }
}
