#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use std::option::Option::None;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl MockIndexOpen {
    pub(crate) fn new(ids: Vec<(u64, u64)>) -> Self {
        MockIndexOpen {
            ids,
            decodes: AtomicUsize::new(0),
            fail_batch_start: None,
            verify_err: None,
            stored_max: None,
        }
    }
}
