use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::string::ToString;

impl MockChecksums {
    pub(crate) fn fail_stored(&self, text: &str) {
        *self.stored.lock().unwrap() = Err(text.to_string());
    }
}
