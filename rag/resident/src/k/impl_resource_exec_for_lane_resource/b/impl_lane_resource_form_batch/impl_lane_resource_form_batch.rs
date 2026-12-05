use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::d::claim_of::ClaimOf;
use crate::k::impl_resource_exec_for_lane_resource::a::formed::Formed;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::lane_resource::GpuLaneResource;
use std::marker::Send;
use std::marker::Sync;
use crate::h::batch_source::BatchSource;
impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static,
{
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
