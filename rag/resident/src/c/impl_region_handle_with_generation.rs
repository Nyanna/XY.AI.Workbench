use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;

impl RegionHandle {
    /// Same region with a new generation.
    pub(crate) fn with_generation(&self, generation: Generation) -> RegionHandle {
        RegionHandle { generation, ..*self }
    }
}

#[cfg(test)]
#[path = "test/impl_region_handle_with_generation.rs"]
mod tests;
