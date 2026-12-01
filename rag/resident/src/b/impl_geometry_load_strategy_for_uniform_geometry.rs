use crate::a::geometry_load_strategy::GeometryLoadStrategy;
use crate::a::uniform_geometry::UniformGeometry;

impl GeometryLoadStrategy for UniformGeometry {
    fn entry_size(&self, _entry: u64) -> u64 {
        self.entry_bytes
    }

    fn segment_of(&self, entry: u64) -> u64 {
        entry / self.entries_per_segment
    }

    fn segment_size(&self, _segment: u64) -> u64 {
        self.entries_per_segment.saturating_mul(self.entry_bytes)
    }
}
