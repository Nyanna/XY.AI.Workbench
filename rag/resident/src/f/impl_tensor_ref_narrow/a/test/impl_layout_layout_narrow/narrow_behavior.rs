use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use std::result::Result::Err;

#[test]
fn narrow_behavior() {
    let l = LayoutLayout::contiguous(&[4, 3], DTypeD::F32);
    let n = l.narrow(0, 1, 2).unwrap();
    assert_eq!(n.shape(), &[2, 3]);
    assert_eq!(n.strides(), l.strides());
    assert!(n.is_contiguous());
    let m = l.narrow(1, 0, 2).unwrap();
    assert!(!m.is_contiguous());
    assert_eq!(l.narrow(0, 4, 0).unwrap().shape(), &[0, 3]);
    assert!(matches!(
        l.narrow(0, 3, 2),
        Err(LayoutError::NarrowOutOfRange { .. })
    ));
    assert!(matches!(
        l.narrow(0, usize::MAX, 2),
        Err(LayoutError::NarrowOutOfRange { .. })
    ));
    assert!(matches!(
        l.narrow(2, 0, 1),
        Err(LayoutError::DimOutOfRange { .. })
    ));
}
