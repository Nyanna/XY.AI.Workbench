use crate::a::mismatch::Mismatch;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn keys(m: &[Mismatch]) -> Vec<&str> {
    m.iter().map(|m| m.key.as_str()).collect()
}
