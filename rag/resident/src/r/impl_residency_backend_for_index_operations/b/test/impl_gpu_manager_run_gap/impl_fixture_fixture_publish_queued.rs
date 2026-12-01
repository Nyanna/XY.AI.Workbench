#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::a::segment_id::SegmentId;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl FixtureFixture {
    /// Publishes everything the queue holds, in order.
    pub(crate) fn publish_queued(&self) -> Vec<SegmentId> {
        self.queue
            .drain()
            .into_iter()
            .map(|seg| self.manager.publish_segment(seg).unwrap())
            .collect()
    }
}
