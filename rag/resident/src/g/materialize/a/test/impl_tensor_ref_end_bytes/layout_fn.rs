use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use crate::a::layout_error::LayoutError;

pub(crate) fn layout(shape: &[usize], strides: &[usize], dtype: DTypeD) -> LayoutLayout {
    LayoutLayout::new(shape.to_vec(), strides.to_vec(), dtype).unwrap()
}
