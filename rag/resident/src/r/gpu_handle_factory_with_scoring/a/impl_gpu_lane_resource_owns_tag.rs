use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::in_flight::InFlight;
use crate::a::lock::lock;
use std::marker::Send;
use std::marker::Sync;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    /// True iff `tag` belongs to a batch in flight of this resource.
    pub(crate) fn owns_tag(&self, tag: u64) -> bool {
        lock(&self.in_flight).contains_key(&tag)
    }
}
