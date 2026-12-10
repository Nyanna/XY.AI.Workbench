use crate::a::batch_key::BatchKey;
use crate::b::batch_payload::BatchPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use std::clone::Clone;
use std::option::Option;
use std::vec::Vec;

impl BatchPayload for TestPayload {
    fn batch_key(&self) -> Option<BatchKey> {
        self.key.clone()
    }

    fn sequences(&self) -> &[Vec<u32>] {
        &self.seqs
    }
}
