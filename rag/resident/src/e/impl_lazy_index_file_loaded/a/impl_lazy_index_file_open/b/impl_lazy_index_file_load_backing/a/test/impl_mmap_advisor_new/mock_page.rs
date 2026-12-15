use crate::a::advice_advice::AdviceAdvice;
use crate::a::page_range::PageRange;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockPage {
    pub(crate) len: u64,
    pub(crate) calls: Mutex<Vec<(AdviceAdvice, PageRange)>>,
    pub(crate) fail: bool,
}
