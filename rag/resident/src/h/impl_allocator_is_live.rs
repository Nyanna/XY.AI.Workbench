use crate::f::allocator::Allocator;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::region_handle::RegionHandle;

impl Allocator {
    pub(crate) fn is_live(&self, region: &RegionHandle) -> bool {
        self.bookkeeping.is_live(region)
    }
}
