use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use std::clone::Clone;
use std::option::Option;

impl BatchMeta for TestMetaLane {
    fn batch_key(&self) -> Option<BatchKey> {
        self.key.clone()
    }

    fn seq_lengths(&self) -> &[usize] {
        &self.lens
    }
}
