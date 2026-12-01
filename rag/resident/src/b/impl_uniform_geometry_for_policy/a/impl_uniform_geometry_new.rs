use crate::a::uniform_geometry::UniformGeometry;
use std::cmp::Ord;

impl UniformGeometry {
    pub(crate) fn new(entry_bytes: u64, entries_per_segment: u64) -> Self {
        Self {
            entry_bytes,
            entries_per_segment: entries_per_segment.max(1),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_uniform_geometry_new.rs"]
mod tests;
