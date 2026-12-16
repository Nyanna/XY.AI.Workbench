use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::page_range::PageRange;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
use crate::a::advice_error::AdviceError::Os;
use std::io::Error;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl AdviceTarget for RecordingAdvisor {
    fn advise(&self, advice: AdviceAdvice, range: PageRange) -> Result<(), AdviceError> {
        self.calls.lock().unwrap().push((range.start, range.end - range.start, advice));
        if self.fail {
            Err(Os(Error::other("rejected")))
        } else {
            Ok(())
        }
    }

    fn len(&self) -> u64 {
        u64::MAX
    }
}
