use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::c::claim_queue::ClaimQueue;
use crate::b::exec_batch::ExecBatch;
use crate::e::formed::Formed;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use log::error;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::time::Instant;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    pub(crate) fn launch(
        &self,
        slot: usize,
        mut lane: Lane,
        formed: Formed<M, P>,
        lease: LeaseResource<Self>,
    ) {
        let Formed { mut batch, claims, entries } = formed;
        let start = Instant::now();
        let outcome = catch_unwind(
            AssertUnwindSafe(|| self.runner.run(&mut lane, &mut batch)),
        );
        match outcome {
            Err(_) => {
                error!("lane batching: runner panicked in run");
                drop(batch);
                self.abandon(slot, lane, claims, lease);
            }
            Ok(Finished) => {
                drop(batch);
                self.conclude(slot, lane, claims, lease, entries, start);
            }
            Ok(Pending) => {
                self.park(slot, lane, batch, claims, lease, entries, start);
            }
        }
    }
}
