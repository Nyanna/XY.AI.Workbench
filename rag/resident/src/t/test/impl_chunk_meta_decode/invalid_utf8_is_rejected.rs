use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::resident_fixtures::extension_of::extension_of;
use crate::t::resident_fixtures::sample_meta::sample_meta;
#[test]
fn invalid_utf8_root_is_rejected() {
    let mut meta = sample_meta();
    meta.root = "ab".into();
    let mut extension = extension_of(&meta);
    extension[9] = 0xff;
    let bytes = encode_meta_extended(
        &meta.path,
        meta.byte_start,
        meta.byte_end,
        &extension,
    );
    assert_eq!(ChunkMeta::decode(& bytes), Err(MetaError::Utf8));
}
#[test]
fn invalid_utf8_path_is_rejected() {
    let mut meta = sample_meta();
    meta.path = "ab".into();
    let mut bytes = meta.encode();
    bytes[8] = 0xfe;
    assert_eq!(ChunkMeta::decode(& bytes), Err(MetaError::Utf8));
}
