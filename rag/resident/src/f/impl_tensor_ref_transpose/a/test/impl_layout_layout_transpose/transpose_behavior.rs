use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use std::result::Result::Err;

#[test]
fn transpose_behavior() {
    let l = LayoutLayout::contiguous(&[2, 3], DTypeD::F32);
    let t = l.transpose(0, 1).unwrap();
    assert_eq!(t.shape(), &[3, 2]);
    assert_eq!(t.strides(), &[4, 12]);
    assert!(!t.is_contiguous());
    assert_eq!(t.transpose(0, 1).unwrap(), l);
    assert_eq!(l.transpose(1, 1).unwrap(), l);
    assert_eq!(
        l.transpose(0, 2),
        Err(LayoutError::DimOutOfRange { dim: 2, rank: 2 })
    );
}
