use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;

#[test]
fn counts() {
    let l = LayoutLayout::contiguous(&[2, 3], DTypeD::F16);
    assert_eq!(l.elem_count(), 6);
    assert_eq!(l.byte_len(), 12);
    let z = LayoutLayout::contiguous(&[2, 0], DTypeD::F16);
    assert_eq!(z.elem_count(), 0);
    assert!(z.is_contiguous());
}
