use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::resident_fixtures::extension_of::extension_of;
use crate::t::resident_fixtures::sample_meta::sample_meta;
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
