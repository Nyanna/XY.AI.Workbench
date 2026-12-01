use std::vec::Vec;

pub(crate) fn reference_input(vector: &[u8], file: &str, start: u64, end: u64) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(&(vector.len() as u64).to_le_bytes());
    buf.extend_from_slice(vector);
    buf.extend_from_slice(&(file.len() as u64).to_le_bytes());
    buf.extend_from_slice(file.as_bytes());
    buf.extend_from_slice(&start.to_le_bytes());
    buf.extend_from_slice(&end.to_le_bytes());
    buf
}
