use crate::a::geometry_load_strategy::GeometryLoadStrategy;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::huge::Huge;

impl GeometryLoadStrategy for Huge {
    fn entry_size(&self, _entry: u64) -> u64 {
        u64::MAX
    }

    fn segment_of(&self, _entry: u64) -> u64 {
        0
    }

    fn segment_size(&self, _segment: u64) -> u64 {
        u64::MAX
    }
}
