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
use std::result::Result::Ok;
use std::time::Instant;
use crate::k::impl_resource_exec_for_lane_resource::a::formed::Formed;
use std::sync::Arc;
use std::sync::atomic::Ordering;
impl<M, P> ResourceExec for CpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
{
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
        let Some(executor) = &self.executor else {
            Self::run_claimed(lease, formed);
            return;
        };
        let Some(executor) = executor.upgrade() else {
            return;
        };
        self.in_flight.fetch_add(1, Ordering::Release);
        if executor.submit(move || Self::run_claimed(lease, formed)).is_err() {
            self.in_flight.fetch_sub(1, Ordering::Release);
            self.notifier.notify_result();
        }
    }
    fn has_capacity(&self) -> bool {
        self.executor
            .as_ref()
            .is_none_or(|executor| {
                executor
                    .upgrade()
                    .is_some_and(|pool| {
                        self.in_flight.load(Ordering::Acquire) < pool.thread_count()
                    })
            })
    }
}
impl<M, P> CpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
{
    fn run_claimed(lease: LeaseResource<Self>, formed: Formed<M, P>) {
        let handle = Arc::clone(lease.handle());
        let active = ActiveWorker::enter(&handle.active_workers);
        let mut lane = handle.lanes.take();
        handle.run(&mut lane, formed);
        handle.lanes.give_back(lane, Instant::now());
        drop(active);
        if handle.executor.is_some() {
            handle.in_flight.fetch_sub(1, Ordering::Release);
        }
        drop(lease);
        handle.notifier.notify_result();
    }
}
