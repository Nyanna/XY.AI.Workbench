use crate::a::chunk_meta::ChunkMeta;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::extension_of::extension_of;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use crate::a::meta_error::MetaError::Truncated;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn every_proper_extension_prefix_is_truncated() {
    let meta = sample_meta();
    let extension = extension_of(&meta);
    for len in 1..extension.len() {
        let bytes = encode_meta_extended(
            &meta.path,
            meta.byte_start,
            meta.byte_end,
            &extension[..len],
        );
        match ChunkMeta::decode(&bytes) {
            Err(Truncated { needed, have }) => {
                assert_eq!(have, len);
                assert!(needed > len as u64, "extension prefix of {len} bytes");
            }
            other => panic!("extension prefix of {len} bytes: {other:?}"),
        }
    }
}
