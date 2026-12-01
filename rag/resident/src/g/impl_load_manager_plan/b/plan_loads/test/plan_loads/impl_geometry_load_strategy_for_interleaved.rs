use crate::a::geometry_load_strategy::GeometryLoadStrategy;
#[cfg(test)]
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::tests::interleaved::Interleaved;

impl GeometryLoadStrategy for Interleaved {
    fn entry_size(&self, _entry: u64) -> u64 {
        10
    }

    fn segment_of(&self, entry: u64) -> u64 {
        entry % 3
    }

    fn segment_size(&self, segment: u64) -> u64 {
        if segment == 2 { 0 } else { 1000 }
    }
}
