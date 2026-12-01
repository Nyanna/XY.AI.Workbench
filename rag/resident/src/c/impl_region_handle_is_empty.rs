use crate::b::region_handle::RegionHandle;

impl RegionHandle {
    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }
}
