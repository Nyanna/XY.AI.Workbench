use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::counting_advisor::CountingAdvisor;
use crate::a::page_range::PageRange;
use crate::a::lock::lock;
use std::result::Result::Ok;
use std::result::Result;

impl AdviceTarget for CountingAdvisor {
    fn advise(&self, advice: AdviceAdvice, range: PageRange) -> Result<(), AdviceError> {
        lock(&self.0).push((range.start, range.end - range.start, advice));
        Ok(())
    }

    fn len(&self) -> u64 {
        u64::MAX
    }
}
