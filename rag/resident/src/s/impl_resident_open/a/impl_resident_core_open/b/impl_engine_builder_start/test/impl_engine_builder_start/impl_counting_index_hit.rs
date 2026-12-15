use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::counting_index::CountingIndex;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl CountingIndex {
    pub(crate) fn hit(&self) {
        self.calls.fetch_add(1, SeqCst);
    }
}
