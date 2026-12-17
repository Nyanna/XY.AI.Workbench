use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;

#[test]
fn scalar() {
    let l = LayoutLayout::contiguous(&[], DTypeD::I64);
    assert_eq!(l.rank(), 0);
    assert_eq!(l.elem_count(), 1);
    assert_eq!(l.byte_len(), 8);
    assert!(l.is_contiguous());
}
