use crate::a::advice_advice::AdviceAdvice::Random;
use crate::a::advice_advice::AdviceAdvice;
use crate::a::advice_error::AdviceError;
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::mock_page::MockPage;
use crate::a::page_range::PageRange;
use crate::c::advise::advise::advise;
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::r_::r;
use std::ops::Deref;

#[test]
fn advise_forwards_once_and_skips_empty() {
    let m = MockPage::new(100, false);
    advise(&m, Random, r(10, 20)).unwrap();
    advise(&m, Random, r(30, 30)).unwrap();
    assert_eq!(* m.calls.lock().unwrap(), vec![(Random, r(10, 20))]);
    assert!(advise(& m, AdviceAdvice::Cold, r(0, 101)).is_err());
    assert_eq!(m.calls.lock().unwrap().len(), 1);
}
