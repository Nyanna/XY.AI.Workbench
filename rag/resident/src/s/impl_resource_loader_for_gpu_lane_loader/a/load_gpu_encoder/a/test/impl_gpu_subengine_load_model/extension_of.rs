use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use std::vec::Vec;

pub(crate) fn extension_of(meta: &ChunkMeta) -> Vec<u8> {
    decode_meta(&meta.encode()).unwrap().extension
}
