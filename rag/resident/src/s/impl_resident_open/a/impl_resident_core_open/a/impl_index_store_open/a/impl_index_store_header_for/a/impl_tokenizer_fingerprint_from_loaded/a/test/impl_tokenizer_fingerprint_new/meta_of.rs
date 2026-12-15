use crate::d::encode_meta_parts::encode_meta_parts;
use std::vec::Vec;

pub(crate) fn meta_of(id: u64) -> Vec<u8> {
    encode_meta_parts(&format!("f/{id}.txt"), id, id + 5)
}
