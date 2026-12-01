use crate::a::selection_error::SelectionError;
use crate::d::impl_profile_selector_select::a::clamp_wish::clamp_wish;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn clamp_behaviour() {
    assert_eq!(clamp_wish(-1.0), Ok(0.0));
    assert_eq!(clamp_wish(2.0), Ok(1.0));
    assert_eq!(clamp_wish(f64::INFINITY), Ok(1.0));
    assert_eq!(clamp_wish(f64::NEG_INFINITY), Ok(0.0));
    assert_eq!(clamp_wish(0.3), Ok(0.3));
    assert_eq!(clamp_wish(f64::NAN), Err(SelectionError::InvalidPrecision));
}
