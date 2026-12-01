use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::owned::owned;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::slot_with::slot_with;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entries_keeps_order_duplicates_and_missing() {
    let index = Arc::new(MockIndexIndex::new(&[1, 2, 3]));
    let m = IndexResidency::new(slot_with(Some(index.clone())), None, Duration::ZERO);
    let ids = [3u64, 1, 9, 3, 2];
    let entries: Vec<_> = ids.iter().map(|&i| (EntryId(i), None)).collect();
    let out = m.read_entries(&entries).await.unwrap();
    assert_eq!(
        out, vec![owned(3), owned(1), OwnedPayload::default(), owned(3), owned(2)]
    );
    assert_eq!(* index.reads.lock().unwrap(), vec![3, 1, 9, 3, 2]);
}
