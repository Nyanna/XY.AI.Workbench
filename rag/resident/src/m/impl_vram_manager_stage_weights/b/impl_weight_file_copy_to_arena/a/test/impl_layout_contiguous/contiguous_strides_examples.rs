use crate::a::d_type::DType;
use crate::b::layout::Layout;

#[test]
fn contiguous_strides_examples() {
    assert_eq!(Layout::contiguous(&[2, 3, 4], DType::F32).strides(), &[48, 16, 4]);
    assert_eq!(Layout::contiguous(&[2, 0, 4], DType::F32).strides(), &[16, 16, 4]);
}
