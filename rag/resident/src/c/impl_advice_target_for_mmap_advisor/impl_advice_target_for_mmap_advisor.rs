use crate::a::advice::Advice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::a::mmap_advisor::MmapAdvisor;
use crate::a::page_range::PageRange;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::advice::Advice::Cold;

impl AdviceTarget for MmapAdvisor {
    fn advise(&self, advice: Advice, range: PageRange) -> Result<(), AdviceError> {
        let native = match advice {
            Advice::WillNeed => memmap2::Advice::WillNeed,
            Advice::Sequential => memmap2::Advice::Sequential,
            Advice::Random => memmap2::Advice::Random,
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
