use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;

#[test]
fn contiguous_strides_examples() {
    assert_eq!(LayoutLayout::contiguous(&[2, 3, 4], DTypeD::F32).strides(), &[48, 16, 4]);
    assert_eq!(LayoutLayout::contiguous(&[2, 0, 4], DTypeD::F32).strides(), &[16, 16, 4]);
}
