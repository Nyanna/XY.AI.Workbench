use crate::a::d_type_d::DTypeD;
use crate::a::resident_error::ResidentError;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use std::iter::Iterator;
use std::vec::Vec;

/// Storage bytes of a deterministic vector with `dimension` values.
pub(crate) fn sample_vector(dtype: DTypeD, dimension: usize) -> Vec<u8> {
    let values: Vec<f32> = (0..dimension)
        .map(|i| i as f32 / dimension as f32 - 0.5)
        .collect();
    encode_vector(dtype, &values).unwrap()
}
