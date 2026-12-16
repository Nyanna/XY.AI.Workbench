use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::meta_subengine::MetaSubengine;
use std::option::Option::None;
use std::option::Option;

impl BatchMeta for MetaSubengine {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }

    fn seq_lengths(&self) -> &[usize] {
        &[]
    }
}
