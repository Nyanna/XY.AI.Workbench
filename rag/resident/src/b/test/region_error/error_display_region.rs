use crate::b::region_error::RegionError;
use std::boxed::Box;
use std::string::ToString;
use crate::b::region_error::RegionError::Overflow;
use std::error::Error;

#[test]
fn error_displayRegion() {
    assert!(!RegionError::Overflow.to_string().is_empty());
    let e: Box<dyn Error> = Box::new(Overflow);
    assert!(!e.to_string().is_empty());
}
