use crate::a::advice::Advice;
use crate::b::advice_target::AdviceTarget;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::g::index_residency::IndexResidency;
use crate::a::owned_payload::OwnedPayload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::attached_index_fn::attachedIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::entry_store_with::entry_store_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::meta_of::meta_of;
use std::clone::Clone;
use std::default::Default;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn entry_store_reads_without_hints_in_auto_mode() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let advisor_dyn: Arc<dyn AdviceTarget> = advisor.clone();
    let m = IndexResidency::new(
        attachedIndex(entry_store_with(&[1, 2])),
        Some(advisor_dyn),
        Duration::ZERO,
    );
    let out = m.read_entries_auto(&[EntryId(2), EntryId(7), EntryId(1)]).await.unwrap();
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].vector, vec![2u8; 8]);
    assert_eq!(out[0].meta, meta_of(2));
    assert_eq!(out[1], OwnedPayload::default());
    assert_eq!(out[2].vector, vec![1u8; 8]);
    assert!(advisor.calls().is_empty());
}
