use crate::a::advice_error::AdviceError;
use crate::a::page_range::PageRange;
use crate::c::advise::a::check_range_page::check_rangePage;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::r_::r;
use std::result::Result::Err;

#[test]
fn check_range_cases() {
    assert!(check_rangePage(r(0, 10), 10).is_ok());
    assert!(check_rangePage(r(5, 5), 10).is_ok());
    assert!(
        matches!(check_rangePage(r(6, 5), 10), Err(AdviceError::StartAfterEnd { start : 6,
        end : 5 }))
    );
    assert!(
        matches!(check_rangePage(r(0, 11), 10), Err(AdviceError::EndBeyondLen { end : 11, len
        : 10 }))
    );
    assert!(
        matches!(check_rangePage(r(20, 15), 10), Err(AdviceError::StartAfterEnd { .. }))
    );
}
