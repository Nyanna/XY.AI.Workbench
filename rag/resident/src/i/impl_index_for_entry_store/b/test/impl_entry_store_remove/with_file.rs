use crate::e::entry_store::EntryStore;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_decoder::MockDecoder;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::with_decoder::with_decoder;
use std::sync::Arc;

pub(crate) fn with_file(rows: &[(u64, u64)], name: &str) -> (EntryStore, Arc<MockChecksums>) {
    with_decoder(MockDecoder::new(rows), name)
}
