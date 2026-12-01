use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_decoder::MockDecoder;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::vec_of::vec_of;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::with_decoder::with_decoder;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn counter_resumes_above_stored_max() {
    let mut d = MockDecoder::new(&[(1, 5)]);
    d.stored_max = Some(20);
    let (s, _) = with_decoder(d, "resume");
    assert_eq!(s.max_stamp(), Some(Stamp(20)));
    assert_eq!(s.subscribe().current(), Stamp(20));
    assert_eq!(s.upsert(EntryId(2), & vec_of(2), b""), Ok(Stamp(21)));
}
