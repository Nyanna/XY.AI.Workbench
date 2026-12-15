use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::d::claim_of::ClaimOf;
use crate::c::claim_queue::ClaimQueue;
use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::in_flight::InFlight;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::d::lease_resource::LeaseResource;
use crate::a::lock::lock;
use log::error;
use log::warn;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Instant;
use std::vec::Vec;
use crate::c::lane_error::LaneError::NoStreamBackend;
use crate::c::lane_error::LaneError::Record;
use std::sync::atomic::Ordering::Relaxed;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    pub(crate) fn park(
        &self,
        slot: usize,
        lane: Lane,
        batch: ExecBatch<P>,
        claims: Vec<ClaimOf<M, P>>,
        lease: LeaseResource<Self>,
        entries: usize,
        start: Instant,
    ) {
        let event = match lane.record_event() {
            Ok(event) => event,
            Err(e) => {
                let cause = match e {
                    Record(inner) => inner,
                    NoStreamBackend => {
                        EventError {
                            device: lane.device(),
                            cause: "lane has no stream backend".to_string(),
                        }
                    }
                };
                error!("lane batching: cannot record event: {cause}");
                self.collect_and_conclude(
                    slot,
                    lane,
                    batch,
                    claims,
                    lease,
                    entries,
                    start,
                    Err(cause),
                );
                return;
            }
        };
        let Some(completion) = &self.completion else {
            warn!(
                "lane batching: pending batch without completion tracker, waiting inline"
            );
            let result = event.wait();
            self.collect_and_conclude(
                slot,
                lane,
                batch,
                claims,
                lease,
                entries,
                start,
                result,
            );
            return;
        };
        let tag = NEXT_TAG.fetch_add(1, Relaxed);
        lock(&self.in_flight)
            .insert(
                tag,
                InFlight {
                    slot,
                    batch,
                    claims,
                    lease,
                    start,
                    entries,
                },
            );
        drop(completion.submit(lane, event, tag));
    }
}

/// Tags are unique per process so that a tag unknown to one resource is never known to another.
pub(crate) static NEXT_TAG: AtomicU64 = AtomicU64::new(1);
