use crate::c::range_cursor::RangeCursor;

impl RangeCursor {
    pub(crate) fn used(&self) -> u64 {
        self.pos
    }
}
