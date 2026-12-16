use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::lcg_cpu::LcgCpu;
use std::iter::Iterator;
use std::vec::Vec;

impl LcgCpu {
    pub(crate) fn vector(&mut self, len: usize) -> Vec<f32> {
        (0..len).map(|_| self.next()).collect()
    }
}
