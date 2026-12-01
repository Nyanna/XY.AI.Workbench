use crate::a::advice::Advice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::page_range::PageRange;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::recording_advisor::RecordingAdvisor;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl AdviceTarget for RecordingAdvisor {
    fn advise(&self, advice: Advice, range: PageRange) -> Result<(), AdviceError> {
        self.calls.lock().unwrap().push((range.start, range.end - range.start, advice));
        if self.fail {
            Err(AdviceError::Os(std::io::Error::other("rejected")))
        } else {
            Ok(())
        }
    }

    fn len(&self) -> u64 {
        u64::MAX
    }
}
