use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_writers_get_unique_stamps() {
    let (s, _) = bare();
    let s = Arc::new(s);
    let mut handles = Vec::new();
    for t in 0..8u64 {
        let s = Arc::clone(&s);
        handles
            .push(
                std::thread::spawn(move || {
                    let mut stamps = Vec::new();
                    for i in 0..100u64 {
                        let id = EntryId(if i % 2 == 0 { t * 1000 + i } else { 1 });
                        stamps.push(s.upsert(id, &vec_of(t as u8), b"").unwrap().0);
                        let snapshot = s.stamps();
                        assert!(snapshot.windows(2).all(| w | w[0].0 < w[1].0));
                    }
                    stamps
                }),
            );
    }
    let mut all: Vec<u64> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 800);
    assert_eq!(s.max_stamp(), Some(Stamp(800)));
    assert_eq!(s.change_seq(), 800);
}
