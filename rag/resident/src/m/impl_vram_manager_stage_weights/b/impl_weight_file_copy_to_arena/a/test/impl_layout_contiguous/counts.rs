use crate::a::d_type::DType;
use crate::b::layout::Layout;

#[test]
fn counts() {
    let l = Layout::contiguous(&[2, 3], DType::F16);
    assert_eq!(l.elem_count(), 6);
    assert_eq!(l.byte_len(), 12);
    let z = Layout::contiguous(&[2, 0], DType::F16);
    assert_eq!(z.elem_count(), 0);
    assert!(z.is_contiguous());
}
