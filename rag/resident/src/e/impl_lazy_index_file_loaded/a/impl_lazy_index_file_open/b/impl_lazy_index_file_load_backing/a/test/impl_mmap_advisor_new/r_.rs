use crate::a::page_range::PageRange;

pub(crate) fn r(start: u64, end: u64) -> PageRange {
    PageRange { start, end }
}
