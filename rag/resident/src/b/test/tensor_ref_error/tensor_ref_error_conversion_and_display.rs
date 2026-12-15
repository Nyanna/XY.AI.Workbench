use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use std::convert::Into;
use std::string::ToString;
use crate::a::layout_error::LayoutError::DimOutOfRange;
use crate::b::tensor_ref_error::TensorRefError::ExceedsRegion;

#[test]
fn tensor_ref_error_conversion_and_display() {
    let e: TensorRefError = DimOutOfRange {
        dim: 1,
        rank: 0,
    }
        .into();
    assert!(matches!(e, TensorRefError::Layout(_)));
    assert!(! e.to_string().is_empty());
    assert!(std::error::Error::source(& e).is_some());
    let x = ExceedsRegion {
        required_end: 5,
        region_len: 4,
    };
    assert!(x.to_string().contains("required_end=5"));
    assert!(std::error::Error::source(& x).is_none());
}
