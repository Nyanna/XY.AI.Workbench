use crate::b::region_error::RegionError;
use std::boxed::Box;
use std::string::ToString;

#[test]
fn error_displayRegion() {
    assert!(!RegionError::Overflow.to_string().is_empty());
    let e: Box<dyn std::error::Error> = Box::new(RegionError::Overflow);
    assert!(!e.to_string().is_empty());
}
