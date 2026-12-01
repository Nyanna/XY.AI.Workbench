use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use std::cmp::PartialEq;

impl RegionHandle {
    /// True when the generation equals `current`.
    pub(crate) fn is_current(&self, current: Generation) -> bool {
        self.generation == current
    }
}
