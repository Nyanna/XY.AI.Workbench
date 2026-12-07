use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::in_flight::InFlight;
use crate::h::lane_resource::GpuLaneResource;
use crate::a::lock::lock;
use std::marker::Send;
use std::marker::Sync;
use std::ops::DerefMut;
use crate::f::finished_lane::FinishedLane;
impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
{
    /// Requires device synchronization. Returns the discarded payloads and returns the lane
    /// to its slot; claims become Abandoned and batch-owned resources are released.
    pub(crate) fn abort_in_flight(
        &self,
        finished: FinishedLane,
    ) -> Result<Vec<P>, FinishedLane> {
        let Some(record) = lock(&self.in_flight).remove(&finished.tag) else {
            return Err(finished);
        };
        self.runner.discard(&record.batch);
        let tasks = record.batch.tasks;
        self.abandon(record.slot, finished.lane, record.claims, record.lease);
        Ok(tasks)
    }
}
