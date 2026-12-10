use crate::d::claim_of::ClaimOf;
use crate::b::exec_batch::ExecBatch;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::d::lease_resource::LeaseResource;
use std::time::Instant;
use std::vec::Vec;

pub(crate) struct InFlight<M, P> {
    pub(crate) slot: usize,
    pub(crate) batch: ExecBatch<P>,
    pub(crate) claims: Vec<ClaimOf<M, P>>,
    pub(crate) lease: LeaseResource<GpuLaneResource<M, P>>,
    pub(crate) start: Instant,
    pub(crate) entries: usize,
}
