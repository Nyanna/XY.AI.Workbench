use crate::a::active_worker::ActiveWorker;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::e::formed::Formed;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::g::lane_pool::LanePool;
use crate::d::lease_resource::LeaseResource;
use crate::b::subengine_notifier::SubengineNotifier;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::sync::Arc;
use std::time::Instant;

impl<M, P> CpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    pub(crate) fn run_claimed(lease: LeaseResource<Self>, formed: Formed<M, P>) {
        let handle = Arc::clone(lease.handle());
        let active = ActiveWorker::enter(&handle.active_workers);
        let mut lane = handle.lanes.take();
        handle.run(&mut lane, formed);
        handle.lanes.give_back(lane, Instant::now());
        drop(active);
        drop(lease);
        handle.notifier.notify_result();
    }
}
