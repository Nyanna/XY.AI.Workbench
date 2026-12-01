use std::vec::Vec;

pub(crate) fn raw(name: &[u8], declared: u64, start: u64, end: u64) -> Vec<u8> {
    let mut v = declared.to_le_bytes().to_vec();
    v.extend_from_slice(name);
    v.extend_from_slice(&start.to_le_bytes());
    v.extend_from_slice(&end.to_le_bytes());
    v
}
