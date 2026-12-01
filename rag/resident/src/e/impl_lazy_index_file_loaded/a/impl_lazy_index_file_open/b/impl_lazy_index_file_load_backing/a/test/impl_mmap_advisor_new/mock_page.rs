use crate::a::advice::Advice;
use crate::a::page_range::PageRange;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockPage {
    pub(crate) len: u64,
    pub(crate) calls: Mutex<Vec<(Advice, PageRange)>>,
    pub(crate) fail: bool,
}
