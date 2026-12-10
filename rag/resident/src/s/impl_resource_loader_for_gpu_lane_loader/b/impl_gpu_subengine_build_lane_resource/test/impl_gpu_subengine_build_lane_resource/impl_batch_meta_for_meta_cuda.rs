use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::meta_cuda::MetaCuda;
use std::option::Option::None;
use std::option::Option;

impl BatchMeta for MetaCuda {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }

    fn seq_lengths(&self) -> &[usize] {
        &[]
    }
}
