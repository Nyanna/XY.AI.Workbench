use crate::a::chunk_meta_version::CHUNK_META_VERSION;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::sample_meta::sample_meta;
use std::ops::Index;

#[test]
fn source_reference_is_path_and_byte_range() {
    let meta = sample_meta();
    let fields = decode_meta(&meta.encode()).unwrap();
    assert_eq!(fields.target_file, meta.path);
    assert_eq!(fields.char_start, meta.byte_start);
    assert_eq!(fields.char_end, meta.byte_end);
    assert_eq!(fields.extension[0], CHUNK_META_VERSION);
    assert_eq!(fields.extension.len(), 37 + meta.root.len());
}
