use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::f::lane_slot::LaneSlot;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    /// Lanes with neither a running nor a pending job.
    pub(crate) fn idle_lanes(&self) -> usize {
        self.slots.iter().filter(|s| !s.busy.load(SeqCst)).count()
    }
}
