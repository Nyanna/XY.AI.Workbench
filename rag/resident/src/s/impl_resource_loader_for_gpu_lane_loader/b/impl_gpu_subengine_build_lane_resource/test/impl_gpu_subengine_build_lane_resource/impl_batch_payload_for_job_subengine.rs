use crate::a::batch_key::BatchKey;
use crate::b::batch_payload::BatchPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::job_subengine::JobSubengine;
use std::option::Option::None;
use std::option::Option;
use std::vec::Vec;

impl BatchPayload for JobSubengine {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }

    fn sequences(&self) -> &[Vec<u32>] {
        &[]
    }
}
