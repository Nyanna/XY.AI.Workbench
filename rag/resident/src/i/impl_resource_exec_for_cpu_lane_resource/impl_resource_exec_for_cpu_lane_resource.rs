use crate::a::batch_limit::BatchLimit;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::e::batch_source::BatchSource;
use crate::c::claim_queue::ClaimQueue;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::e::formed::Formed;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::d::lease_resource::LeaseResource;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use log::error;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Ok;

impl<M, P> ResourceExec for CpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    type Entry = ClaimQueue<M, P, (), ()>;

    fn execute(&self, mut entry: Self::Entry, lease: LeaseResource<Self>) {
        let Some(seed) = entry.take_payload() else {
            return;
        };
        let source = BatchSource {
            own: &self.own,
            shared: self.shared.as_deref(),
            filter: &self.filter,
            limit: &self.limit,
        };
        let Ok(formed) = catch_unwind(
            AssertUnwindSafe(|| source.form_batch(entry, seed)),
        ) else {
            error!("cpu lane batching: panic while forming a batch");
            return;
        };
        Self::run_claimed(lease, formed);
    }

    fn has_capacity(&self) -> bool {
        true
    }
}
