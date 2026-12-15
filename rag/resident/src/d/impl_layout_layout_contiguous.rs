use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::c::contiguous_strides::contiguous_strides;

impl LayoutLayout {
    pub(crate) fn contiguous(shape: &[usize], dtype: DTypeD) -> LayoutLayout {
        LayoutLayout {
            shape: shape.to_vec(),
            strides: contiguous_strides(shape, dtype),
            dtype,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_layout_layout_contiguous.rs"]
mod tests;
