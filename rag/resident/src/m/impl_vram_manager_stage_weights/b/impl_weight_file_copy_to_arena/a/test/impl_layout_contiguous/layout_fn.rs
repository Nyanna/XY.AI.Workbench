use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::a::layout_error::LayoutError;

pub(crate) fn layout(shape: &[usize], strides: &[usize], dtype: DType) -> Layout {
    Layout::new(shape.to_vec(), strides.to_vec(), dtype).unwrap()
}
