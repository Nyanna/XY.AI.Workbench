use crate::a::advice::Advice;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::call_index::CallIndex;
use std::default::Default;
use std::sync::Mutex;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct RecordingAdvisor {
    pub(crate) calls: Mutex<Vec<CallIndex>>,
    pub(crate) fail: bool,
}
