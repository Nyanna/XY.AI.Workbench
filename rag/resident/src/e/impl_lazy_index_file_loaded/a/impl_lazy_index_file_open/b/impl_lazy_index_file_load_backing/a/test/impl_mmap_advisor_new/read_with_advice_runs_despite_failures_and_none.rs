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
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_with_advice_runs_despite_failures_and_none() {
    let m = Arc::new(MockPage::new(100, true));
    let src: Arc<dyn AdviceTarget> = m.clone();
    assert_eq!(
        read_with_advice(Some(src.clone()), r(0, 10), Some(Advice::Cold), || 1). await
        .unwrap(), 1
    );
    assert_eq!(
        read_with_advice(Some(src.clone()), r(0, 500), None, || 2). await .unwrap(), 2
    );
    assert_eq!(read_with_advice(Some(src), r(4, 4), None, || 3). await .unwrap(), 3);
    assert_eq!(m.calls.lock().unwrap().len(), 1);
    assert_eq!(read_with_advice(None, r(0, 1), None, || 4). await .unwrap(), 4);
}
