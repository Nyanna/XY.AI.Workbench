use std::sync::atomic::Ordering::SeqCst;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;

impl Probe {
    pub(crate) fn activations(&self) -> usize {
        self.activations.load(SeqCst)
    }
}
