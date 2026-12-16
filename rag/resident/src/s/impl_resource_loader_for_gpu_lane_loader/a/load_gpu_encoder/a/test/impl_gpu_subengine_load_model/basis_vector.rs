use std::ops::IndexMut;
use std::vec::Vec;

/// Unit vector along axis `axis`.
pub(crate) fn basis_vector(dimension: usize, axis: usize) -> Vec<f32> {
    let mut values = vec![0.0; dimension];
    values[axis] = 1.0;
    values
}
