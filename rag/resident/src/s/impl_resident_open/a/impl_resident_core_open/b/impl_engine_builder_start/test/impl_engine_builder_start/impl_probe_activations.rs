#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use std::sync::atomic::Ordering;

impl Probe {
    pub(crate) fn activations(&self) -> usize {
        self.activations.load(Ordering::SeqCst)
    }
}
