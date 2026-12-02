use crate::a::d_type::DType;
use crate::t::encode_vector::encode_vector;
use std::iter::Iterator;
use std::vec::Vec;

/// Storage bytes of a deterministic vector with `dimension` values.
pub(crate) fn sample_vector(dtype: DType, dimension: usize) -> Vec<u8> {
    let values: Vec<f32> = (0..dimension)
        .map(|i| i as f32 / dimension as f32 - 0.5)
        .collect();
    encode_vector(dtype, &values).unwrap()
}
