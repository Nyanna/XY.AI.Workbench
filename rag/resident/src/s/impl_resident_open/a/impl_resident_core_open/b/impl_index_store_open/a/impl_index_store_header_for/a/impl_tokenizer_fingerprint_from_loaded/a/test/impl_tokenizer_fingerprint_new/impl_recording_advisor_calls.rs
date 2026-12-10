use crate::a::advice::Advice;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::call_index::CallIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
use std::clone::Clone;
use std::vec::Vec;

impl RecordingAdvisor {
    pub(crate) fn calls(&self) -> Vec<CallIndex> {
        self.calls.lock().unwrap().clone()
    }
}
