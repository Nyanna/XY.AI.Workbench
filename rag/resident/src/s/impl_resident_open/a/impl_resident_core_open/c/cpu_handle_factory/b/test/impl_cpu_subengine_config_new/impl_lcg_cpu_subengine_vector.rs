#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::lcg_cpu_subengine::LcgCpuSubengine;
use std::iter::Iterator;
use std::vec::Vec;

impl LcgCpuSubengine {
    pub(crate) fn vector(&mut self, len: usize) -> Vec<f32> {
        (0..len).map(|_| self.next()).collect()
    }
}
