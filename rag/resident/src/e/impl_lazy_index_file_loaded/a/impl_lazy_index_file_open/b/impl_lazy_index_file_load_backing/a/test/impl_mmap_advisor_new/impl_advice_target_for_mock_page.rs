use crate::a::advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::b::advice_target::AdviceTarget;
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::mock_page::MockPage;
use crate::a::page_range::PageRange;
use std::io;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::advice_error::AdviceError::Os;
use std::io::Error;

impl AdviceTarget for MockPage {
    fn advise(&self, advice: AdviceAdvice, range: PageRange) -> Result<(), AdviceError> {
        self.calls.lock().unwrap().push((advice, range));
        if self.fail {
            Err(Os(Error::from_raw_os_error(22)))
        } else {
            Ok(())
        }
    }

    fn len(&self) -> u64 {
        self.len
    }
}
