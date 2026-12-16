use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::extension_of::extension_of;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use std::result::Result::Err;

#[test]
fn trailing_extension_bytes_are_rejected() {
    let meta = sample_meta();
    let mut extension = extension_of(&meta);
    extension.extend_from_slice(&[0, 0, 0]);
    let bytes = encode_meta_extended(
        &meta.path,
        meta.byte_start,
        meta.byte_end,
        &extension,
    );
    assert_eq!(ChunkMeta::decode(& bytes), Err(MetaError::Trailing { extra : 3 }));
}
