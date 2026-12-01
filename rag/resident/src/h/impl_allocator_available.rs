use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;

impl Allocator {
    /// Bytes available right now; pending regions are still live and do not count.
    pub(crate) fn available(&self) -> u64 {
        self.capacity.saturating_sub(self.bookkeeping.live_bytes(self.arena))
    }
}
