use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lcg_cpu_subengine::LcgCpuSubengine;
use std::iter::Iterator;
use std::vec::Vec;

impl LcgCpuSubengine {
    pub(crate) fn vector(&mut self, len: usize) -> Vec<f32> {
        (0..len).map(|_| self.next()).collect()
    }
}
