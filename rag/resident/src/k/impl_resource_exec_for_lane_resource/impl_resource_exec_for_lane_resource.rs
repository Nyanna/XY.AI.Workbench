use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::c::claim_queue::ClaimQueue;
use crate::k::impl_resource_exec_for_lane_resource::a::formed::Formed;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::h::lane_resource::GpuLaneResource;
use crate::f::lane_slot::LaneSlot;
use crate::d::lease_resource::LeaseResource;
use crate::e::resource_exec::ResourceExec;
use crate::b::subengine_notifier::SubengineNotifier;
use log::error;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::ops::Index;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;

impl<M, P> ResourceExec for GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    type Entry = ClaimQueue<M, P, (), ()>;

    fn execute(&self, mut entry: ClaimQueue<M, P, (), ()>, lease: LeaseResource<Self>) {
        let Some(seed) = entry.take_payload() else {
            return;
        };
        let (slot, lane) = self.acquire_lane();
        let formed = catch_unwind(AssertUnwindSafe(|| self.form_batch(entry, seed)));
        match formed {
            Ok(formed) => self.launch(slot, lane, formed, lease),
            Err(_) => {
                error!("lane batching: panic while forming a batch");
                drop(lease);
                self.slots[slot].give_back(lane);
                self.notifier.notify_result();
            }
        }
    }

    fn has_capacity(&self) -> bool {
        self.idle_lanes() > 0
    }
}
