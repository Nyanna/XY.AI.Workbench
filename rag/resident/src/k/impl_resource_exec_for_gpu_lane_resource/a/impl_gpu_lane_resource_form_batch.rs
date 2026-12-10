use crate::a::batch_limit::BatchLimit;
use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::e::batch_source::BatchSource;
use crate::d::claim_of::ClaimOf;
use crate::c::claim_queue::ClaimQueue;
use crate::e::formed::Formed;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::d::queue::Queue;
use std::marker::Send;
use std::marker::Sync;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    pub(crate) fn form_batch(&self, seed_claim: ClaimOf<M, P>, seed: P) -> Formed<M, P> {
        BatchSource {
            own: &self.own,
            shared: self.shared.as_deref(),
            filter: &self.filter,
            limit: &self.limit,
        }
            .form_batch(seed_claim, seed)
    }
}
