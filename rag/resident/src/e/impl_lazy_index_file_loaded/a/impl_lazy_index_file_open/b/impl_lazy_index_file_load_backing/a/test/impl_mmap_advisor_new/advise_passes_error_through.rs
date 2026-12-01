use crate::a::advice::Advice;
use crate::a::advice_error::AdviceError;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::mock_page::MockPage;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::r_::r;
use std::result::Result::Err;

#[test]
fn advise_passes_error_through() {
    let m = MockPage::new(100, true);
    assert!(matches!(advise(& m, Advice::Cold, r(0, 10)), Err(AdviceError::Os(_))));
}
