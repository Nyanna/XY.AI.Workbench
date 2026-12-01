use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::vec_of::vec_of;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::with_file::with_file;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn subscribe_starts_at_max_and_publishes() {
    let (s, _) = with_file(&[(1, 5)], "subscribe");
    let mut observer = s.subscribe();
    assert_eq!(observer.current(), Stamp(5));
    let stamp = s.upsert(EntryId(2), &vec_of(2), b"").unwrap();
    assert_eq!(observer.wait_newer(Some(Duration::from_millis(500))), Some(stamp));
    s.remove(EntryId(2)).unwrap();
    assert_eq!(observer.wait_newer(Some(Duration::from_millis(500))), Some(Stamp(7)));
    assert_eq!(s.subscribe().current(), Stamp(7));
}
