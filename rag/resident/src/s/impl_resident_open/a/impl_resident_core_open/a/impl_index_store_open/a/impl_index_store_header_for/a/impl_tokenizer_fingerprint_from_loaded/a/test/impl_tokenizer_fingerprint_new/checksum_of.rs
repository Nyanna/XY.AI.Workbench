use std::convert::From;
use std::ops::FnMut;

pub(crate) fn checksum_of(vector: &[u8], file: &str, start: u64, end: u64) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    feed(vector);
    feed(&(file.len() as u64).to_le_bytes());
    feed(file.as_bytes());
    feed(&start.to_le_bytes());
    feed(&end.to_le_bytes());
    h
}
