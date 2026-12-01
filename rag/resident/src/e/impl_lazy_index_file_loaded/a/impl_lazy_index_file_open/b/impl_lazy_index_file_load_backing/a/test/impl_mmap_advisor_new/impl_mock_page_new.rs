use crate::a::advice::Advice;
#[cfg(test)]
use crate::e::impl_lazy_index_file_loaded::a::impl_lazy_index_file_open::b::impl_lazy_index_file_load_backing::a::impl_mmap_advisor_new::tests::mock_page::MockPage;
use crate::a::page_range::PageRange;
use std::sync::Mutex;
use std::vec::Vec;

impl MockPage {
    pub(crate) fn new(len: u64, fail: bool) -> Self {
        Self {
            len,
            calls: Mutex::new(Vec::new()),
            fail,
        }
    }
}
