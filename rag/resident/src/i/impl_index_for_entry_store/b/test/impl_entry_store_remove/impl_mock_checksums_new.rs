use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Mutex;
use std::vec::Vec;

impl MockChecksums {
    pub(crate) fn new(stored: Vec<(EntryId, u64)>) -> Self {
        MockChecksums {
            stored: Mutex::new(Ok(stored)),
            fail_for: Mutex::new(None),
        }
    }
}
