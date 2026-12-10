use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::c::encode_meta_extended::encode_meta_extended;
use std::result::Result::Err;

#[test]
fn plain_source_reference_without_extension_is_truncated() {
    let bytes = encode_meta_extended("a.rs", 0, 4, &[]);
    assert_eq!(
        ChunkMeta::decode(& bytes), Err(MetaError::Truncated { needed : 9, have : 0 })
    );
}
