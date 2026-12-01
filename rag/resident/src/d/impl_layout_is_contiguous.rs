use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::c::contiguous_strides::contiguous_strides;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl Layout {
    pub(crate) fn is_contiguous(&self) -> bool {
        let expected = contiguous_strides(&self.shape, self.dtype);
        self.shape
            .iter()
            .zip(self.strides.iter().zip(expected.iter()))
            .all(|(&size, (s, e))| size <= 1 || s == e)
            || self.elem_count() == 0
    }
}
