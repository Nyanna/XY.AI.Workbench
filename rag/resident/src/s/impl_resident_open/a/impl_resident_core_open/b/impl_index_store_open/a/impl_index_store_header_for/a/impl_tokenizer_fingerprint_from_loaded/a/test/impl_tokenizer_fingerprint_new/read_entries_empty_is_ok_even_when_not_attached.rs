use crate::a::advice::Advice;
use crate::b::advice_target::AdviceTarget;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::slot_with::slot_with;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entries_empty_is_ok_even_when_not_attached() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let advisor_dyn: Arc<dyn AdviceTarget> = advisor.clone();
    let m = IndexResidency::new(slot_with(None), Some(advisor_dyn), Duration::ZERO);
    assert_eq!(m.read_entries(& []). await, Ok(vec![]));
    assert_eq!(m.read_entries_auto(& []). await, Ok(vec![]));
    assert!(advisor.calls().is_empty());
}
