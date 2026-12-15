use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;

pub(crate) fn layout(shape: &[usize], strides: &[usize], dtype: DTypeD) -> LayoutLayout {
    LayoutLayout::new(shape.to_vec(), strides.to_vec(), dtype).unwrap()
}
