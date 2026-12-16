use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn every_proper_prefix_is_rejected() {
    let bytes = sample_meta().encode();
    for len in 1..bytes.len() {
        assert!(
            matches!(ChunkMeta::decode(& bytes[..len]), Err(MetaError::Truncated { ..
            })), "prefix of {len} bytes"
        );
    }
}
