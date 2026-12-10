use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::br_::br;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::owned_owned::ownedOwned;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::residency::residency;
use std::clone::Clone;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn concurrent_reads_are_supported() {
    let ids: Vec<u64> = (0..16).collect();
    let advisor = Arc::new(RecordingAdvisor::default());
    let m = Arc::new(
        residency(Arc::new(MockIndexIndex::new(&ids)), &advisor, Duration::ZERO),
    );
    let mut tasks = Vec::new();
    for i in 0..16u64 {
        let m = m.clone();
        tasks
            .push(
                tokio::spawn(async move {
                    let a = m
                        .read_entry(EntryId(i), Some(br(i, 1, i * 8, 8)))
                        .await
                        .unwrap();
                    let b = m.read_entries_auto(&[EntryId(i)]).await.unwrap();
                    (a, b)
                }),
            );
    }
    for (i, task) in tasks.into_iter().enumerate() {
        let (a, b) = task.await.unwrap();
        assert_eq!(a, ownedOwned(i as u64));
        assert_eq!(b, vec![ownedOwned(i as u64)]);
    }
    m.mark_idle_cold(Instant::now());
}
