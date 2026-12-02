use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::resident_fixtures::extension_of::extension_of;
use crate::t::resident_fixtures::sample_meta::sample_meta;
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
