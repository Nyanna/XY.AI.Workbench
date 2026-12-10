use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::d::claim_of::ClaimOf;
use crate::c::claim_queue::ClaimQueue;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use log::error;
use std::marker::Send;
use std::marker::Sync;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Instant;
use std::vec::Vec;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn collect_and_conclude(
        &self,
        slot: usize,
        mut lane: Lane,
        batch: ExecBatch<P>,
        claims: Vec<ClaimOf<M, P>>,
        lease: LeaseResource<Self>,
        entries: usize,
        start: Instant,
        result: Result<(), EventError>,
    ) {
        let outcome = catch_unwind(
            AssertUnwindSafe(|| { self.runner.collect(&mut lane, batch, result) }),
        );
        match outcome {
            Ok(()) => self.conclude(slot, lane, claims, lease, entries, start),
            Err(_) => {
                error!("lane batching: runner panicked in collect");
                self.abandon(slot, lane, claims, lease);
            }
        }
    }
}
