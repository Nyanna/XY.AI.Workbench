use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::c::claim_queue::ClaimQueue;
use crate::b::event_error::EventError;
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

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    /// Called for a finished lane whose tag belongs to this resource. `Err`: unknown tag, lane returned unchanged.
    pub(crate) fn on_finished(&self, finished: FinishedLane) -> Result<(), FinishedLane> {
        let Some(record) = lock(&self.in_flight).remove(&finished.tag) else {
            return Err(finished);
        };
        let FinishedLane { lane, result, .. } = finished;
        self.collect_and_conclude(
            record.slot,
            lane,
            record.batch,
            record.claims,
            record.lease,
            record.entries,
            record.start,
            result,
        );
        Ok(())
    }
}
