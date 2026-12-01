#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::mock_source::MockSource;
use std::clone::Clone;
use std::vec::Vec;

impl MockSource {
    pub(crate) fn saved(&self) -> Vec<u64> {
        self.saved.lock().unwrap().clone()
    }
}
