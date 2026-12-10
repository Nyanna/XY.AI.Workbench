use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::c::contiguous_strides::contiguous_strides;

impl Layout {
    pub(crate) fn contiguous(shape: &[usize], dtype: DType) -> Layout {
        Layout {
            shape: shape.to_vec(),
            strides: contiguous_strides(shape, dtype),
            dtype,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_layout_contiguous.rs"]
mod tests;
