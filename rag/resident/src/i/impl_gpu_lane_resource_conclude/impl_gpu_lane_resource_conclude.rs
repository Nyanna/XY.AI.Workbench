use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::d::claim_of::ClaimOf;
use crate::c::claim_queue::ClaimQueue;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::f::lane_slot::LaneSlot;
use crate::d::lease_resource::LeaseResource;
use crate::b::load_meter::LoadMeter;
use crate::b::subengine_notifier::SubengineNotifier;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::ops::Index;
use std::result::Result::Ok;
use std::time::Instant;
use std::vec::Vec;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    pub(crate) fn conclude(
        &self,
        slot: usize,
        lane: Lane,
        claims: Vec<ClaimOf<M, P>>,
        lease: LeaseResource<Self>,
        entries: usize,
        start: Instant,
    ) {
        let elapsed = start.elapsed();
        if !elapsed.is_zero() {
            self.slots[slot].meter.record(entries, elapsed);
        }
        for claim in claims {
            claim.complete(Ok(()));
        }
        drop(lease);
        self.slots[slot].give_back(lane);
        self.notifier.notify_result();
    }
}
