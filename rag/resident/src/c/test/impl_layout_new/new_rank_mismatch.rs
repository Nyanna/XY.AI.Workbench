use crate::a::d_type::DType;
use crate::b::layout::Layout;
use crate::a::layout_error::LayoutError;
use std::result::Result::Err;

#[test]
fn new_rank_mismatch() {
    assert_eq!(
        Layout::new(vec![1, 2], vec![4], DType::F32),
        Err(LayoutError::RankMismatch {
            shape_rank: 2,
            strides_rank: 1
        })
    );
}
