use crate::b::region_error::RegionError::Overflow;
use std::boxed::Box;
use std::error::Error;
use std::string::ToString;

#[test]
fn error_displayRegion() {
    assert!(!Overflow.to_string().is_empty());
    let e: Box<dyn Error> = Box::new(Overflow);
    assert!(!e.to_string().is_empty());
}
