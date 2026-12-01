use crate::a::advice::Advice;
use crate::a::advice_error::AdviceError;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::mock_page::MockPage;
use crate::a::page_range::PageRange;
use crate::d::prefetch::prefetch;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::r_::r;
use std::ops::Deref;

#[test]
fn prefetch_is_will_need() {
    let m = MockPage::new(100, false);
    prefetch(&m, r(1, 2)).unwrap();
    assert_eq!(* m.calls.lock().unwrap(), vec![(Advice::WillNeed, r(1, 2))]);
}
