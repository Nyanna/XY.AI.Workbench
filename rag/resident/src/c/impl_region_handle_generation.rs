use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;

impl RegionHandle {
    pub(crate) fn generation(&self) -> Generation {
        self.generation
    }
}
