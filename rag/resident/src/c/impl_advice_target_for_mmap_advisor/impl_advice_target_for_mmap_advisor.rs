use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::mmap_advisor::MmapAdvisor;
use crate::a::page_range::PageRange;
use crate::a::advice_advice::AdviceAdvice::Cold;
use memmap2::Advice;
use std::result::Result::Ok;
use std::result::Result;

impl AdviceTarget for MmapAdvisor {
    fn advise(&self, advice: AdviceAdvice, range: PageRange) -> Result<(), AdviceError> {
        let native = match advice {
            AdviceAdvice::WillNeed => Advice::WillNeed,
            AdviceAdvice::Sequential => Advice::Sequential,
            AdviceAdvice::Random => Advice::Random,
            Cold => return self.advise_cold(range),
        };
        self.map
            .advise_range(
                native,
                range.start as usize,
                (range.end - range.start) as usize,
            )?;
        Ok(())
    }

    fn len(&self) -> u64 {
        self.map.len() as u64
    }
}
