use std::sync::atomic::Ordering::SeqCst;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::counting_index::CountingIndex;

impl CountingIndex {
    pub(crate) fn calls(&self) -> usize {
        self.calls.load(SeqCst)
    }
}
