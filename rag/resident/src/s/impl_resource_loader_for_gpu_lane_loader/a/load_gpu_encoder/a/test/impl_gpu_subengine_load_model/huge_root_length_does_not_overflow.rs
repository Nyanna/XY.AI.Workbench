use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::extension_of::extension_of;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use std::ops::IndexMut;
use std::result::Result::Err;

#[test]
fn huge_root_length_does_not_overflow() {
    let meta = sample_meta();
    let mut extension = extension_of(&meta);
    extension[1..9].copy_from_slice(&u64::MAX.to_le_bytes());
    let bytes = encode_meta_extended(
        &meta.path,
        meta.byte_start,
        meta.byte_end,
        &extension,
    );
    assert!(matches!(ChunkMeta::decode(& bytes), Err(MetaError::Truncated { .. })));
}
