use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::b::layout_layout::LayoutLayout;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn narrow_offset() {
    let l = LayoutLayout::contiguous(&[4, 3], DTypeD::F32);
    assert_eq!(l.narrow_offset_bytes(0, 2), Ok(24));
    assert_eq!(l.narrow_offset_bytes(0, 4), Ok(48));
    assert_eq!(
        l.narrow_offset_bytes(0, 5),
        Err(LayoutError::NarrowOutOfRange {
            dim: 0,
            start: 5,
            len: 0,
            size: 4
        })
    );
    assert_eq!(
        l.narrow_offset_bytes(2, 0),
        Err(LayoutError::DimOutOfRange { dim: 2, rank: 2 })
    );
}
