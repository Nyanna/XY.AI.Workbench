use crate::a::compute_error::ComputeError::Overflow;
use crate::a::compute_error::ComputeError;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn alloc_zeros(len: usize) -> Result<Vec<f32>, ComputeError> {
    let mut v: Vec<f32> = Vec::new();
    v.try_reserve_exact(len).map_err(|_| Overflow)?;
    v.resize(len, 0.0);
    Ok(v)
}
