use std::vec::Vec;

pub(crate) fn file_meta(id: u64) -> Vec<u8> {
    vec![id as u8; 3]
}
