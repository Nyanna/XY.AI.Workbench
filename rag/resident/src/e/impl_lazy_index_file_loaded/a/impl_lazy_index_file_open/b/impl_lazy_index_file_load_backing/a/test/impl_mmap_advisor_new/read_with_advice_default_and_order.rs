use crate::a::advice::Advice;
use crate::b::advice_target::AdviceTarget;
use crate::a::blocking_error::BlockingError;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::mock_page::MockPage;
use crate::a::page_range::PageRange;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::r_::r;
use crate::d::read_with_advice::read_with_advice;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_with_advice_default_and_order() {
    let m = Arc::new(MockPage::new(100, false));
    let src: Arc<dyn AdviceTarget> = m.clone();
    let m2 = m.clone();
    let seen = read_with_advice(
            Some(src),
            r(0, 10),
            None,
            move || { m2.calls.lock().unwrap().len() },
        )
        .await
        .unwrap();
    assert_eq!(seen, 1);
    assert_eq!(m.calls.lock().unwrap() [0].0, Advice::WillNeed);
}
