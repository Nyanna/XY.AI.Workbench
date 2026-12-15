use crate::a::d_type_d::DTypeD;
use std::cmp::Ord;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::vec::Vec;

pub(crate) fn contiguous_strides(shape: &[usize], dtype: DTypeD) -> Vec<usize> {
    let mut strides = vec![0; shape.len()];
    let mut acc = dtype.size_in_bytes();
    for i in (0..shape.len()).rev() {
        strides[i] = acc;
        acc *= shape[i].max(1);
    }
    strides
}
