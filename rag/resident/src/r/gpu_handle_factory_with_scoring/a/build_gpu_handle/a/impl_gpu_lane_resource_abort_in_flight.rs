use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::c::claim_queue::ClaimQueue;
use crate::b::exec_batch::ExecBatch;
use crate::f::finished_lane::FinishedLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::in_flight::InFlight;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::a::lock::lock;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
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
        let Some(mut record) = lock(&self.in_flight).remove(&finished.tag) else {
            return Err(finished);
        };
        self.runner.discard(&mut record.batch);
        let tasks = record.batch.tasks;
        self.abandon(record.slot, finished.lane, record.claims, record.lease);
        Ok(tasks)
    }
}
