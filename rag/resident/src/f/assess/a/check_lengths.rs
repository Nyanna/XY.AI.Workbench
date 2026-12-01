use crate::a::length_mismatch::LengthMismatch;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn check_lengths(a: &[f32], b: &[f32]) -> Result<(), LengthMismatch> {
    if a.len() != b.len() {
        return Err(LengthMismatch { left: a.len(), right: b.len() });
    }
    Ok(())
}
