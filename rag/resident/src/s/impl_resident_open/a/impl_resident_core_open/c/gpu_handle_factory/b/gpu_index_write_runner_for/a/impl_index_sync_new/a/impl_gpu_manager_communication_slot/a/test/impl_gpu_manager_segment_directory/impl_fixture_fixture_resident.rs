use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::segment_id::SegmentId;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::iter::Iterator;
use std::vec::Vec;

impl FixtureFixture {
    /// Entries 1..=count are put into the index, loaded, published and bound.
    pub(crate) fn resident(&self, count: u64) {
        for id in 1..=count {
            self.put(id, 2, id as f32);
        }
        let ids: Vec<u64> = (1..=count).collect();
        self.manager.ensure(&set(&ids)).unwrap();
        self.publish_queued();
        self.apply();
    }
}
