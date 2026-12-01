use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::b::entry_data::EntryData;
use crate::a::source_ref::SourceRef;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_sync_staticEntry() {
    fn check<T: Send + Sync + 'static>() {}
    check::<SourceRef>();
    check::<EntryData>();
    check::<ChecksumMismatch>();
}
