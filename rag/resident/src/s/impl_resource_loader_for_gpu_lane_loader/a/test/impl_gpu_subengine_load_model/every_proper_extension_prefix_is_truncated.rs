use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::extension_of::extension_of;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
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
            Err(MetaError::Truncated { needed, have }) => {
                assert_eq!(have, len);
                assert!(needed > len as u64, "extension prefix of {len} bytes");
            }
            other => panic!("extension prefix of {len} bytes: {other:?}"),
        }
    }
}
