use crate::a::d_type::DTypeD;
use crate::b::layout::LayoutLayout;
use crate::a::layout_error::LayoutError;
use std::result::Result::Err;

#[test]
fn new_rank_mismatch() {
    assert_eq!(
        LayoutLayout::new(vec![1, 2], vec![4], DTypeD::F32),
        Err(LayoutError::RankMismatch {
            shape_rank: 2,
            strides_rank: 1
        })
    );
}
