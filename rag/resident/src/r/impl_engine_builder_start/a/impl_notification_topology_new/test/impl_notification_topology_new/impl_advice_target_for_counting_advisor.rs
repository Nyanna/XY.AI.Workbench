use crate::a::advice::Advice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counting_advisor::CountingAdvisor;
use crate::a::page_range::PageRange;
use crate::a::lock::lock;
use std::result::Result::Ok;
use std::result::Result;

impl AdviceTarget for CountingAdvisor {
    fn advise(&self, advice: Advice, range: PageRange) -> Result<(), AdviceError> {
        lock(&self.0).push((range.start, range.end - range.start, advice));
        Ok(())
    }

    fn len(&self) -> u64 {
        u64::MAX
    }
}
