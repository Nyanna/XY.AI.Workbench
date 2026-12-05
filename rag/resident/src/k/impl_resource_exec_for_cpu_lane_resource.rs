use crate::a::active_worker::ActiveWorker;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::c::claim_queue::ClaimQueue;
use crate::d::lease_resource::LeaseResource;
use crate::e::resource_exec::ResourceExec;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::batch_source::BatchSource;
use crate::h::cpu_lane_resource::CpuLaneResource;
use log::error;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::time::Instant;
impl<M, P> ResourceExec for CpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
{
    type Entry = ClaimQueue<M, P, (), ()>;
    fn execute(&self, mut entry: ClaimQueue<M, P, (), ()>, lease: LeaseResource<Self>) {
        let Some(seed) = entry.take_payload() else {
            return;
        };
        let active = ActiveWorker::enter(&self.active_workers);
        let mut lane = self.lanes.take();
        let source = BatchSource {
            own: &self.own,
            shared: self.shared.as_deref(),
            filter: &self.filter,
            limit: &self.limit,
        };
        match catch_unwind(AssertUnwindSafe(|| source.form_batch(entry, seed))) {
            Ok(formed) => self.run(&mut lane, formed),
            Err(_) => error!("cpu lane batching: panic while forming a batch"),
        }
        drop(lease);
        self.lanes.give_back(lane, Instant::now());
        drop(active);
        self.notifier.notify_result();
    }
    /// Always true: a worker that executes gets a lane of its own.
    fn has_capacity(&self) -> bool {
        true
    }
}
