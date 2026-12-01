use crate::a::pin_count::PinCount;

impl PinCount {
    pub(crate) fn is_unpinned(&self) -> bool {
        self.count() == 0
    }
}
