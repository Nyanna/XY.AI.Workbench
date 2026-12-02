use crate::c::decode_meta::decode_meta;
use crate::t::chunk_meta::ChunkMeta;
use std::vec::Vec;

pub(crate) fn extension_of(meta: &ChunkMeta) -> Vec<u8> {
    decode_meta(&meta.encode()).unwrap().extension
}
