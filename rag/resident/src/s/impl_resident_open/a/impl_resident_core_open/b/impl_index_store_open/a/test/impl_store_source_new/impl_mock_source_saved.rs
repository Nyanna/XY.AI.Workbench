#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use std::clone::Clone;
use std::vec::Vec;

impl MockSource {
    pub(crate) fn saved(&self) -> Vec<u64> {
        self.saved.lock().unwrap().clone()
    }
}
