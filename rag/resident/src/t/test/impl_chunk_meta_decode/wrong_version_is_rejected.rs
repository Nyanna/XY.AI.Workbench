use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::resident_fixtures::extension_of::extension_of;
use crate::t::resident_fixtures::sample_meta::sample_meta;
#[test]
fn wrong_version_is_rejected() {
    let meta = sample_meta();
    let mut extension = extension_of(&meta);
    extension[0] = 99;
    let bytes = encode_meta_extended(
        &meta.path,
        meta.byte_start,
        meta.byte_end,
        &extension,
    );
    assert_eq!(
        ChunkMeta::decode(& bytes), Err(MetaError::Version { expected : 1, found : 99 })
    );
}
#[test]
fn plain_source_reference_without_extension_is_truncated() {
    let bytes = encode_meta_extended("a.rs", 0, 4, &[]);
    assert_eq!(
        ChunkMeta::decode(& bytes), Err(MetaError::Truncated { needed : 9, have : 0 })
    );
}
