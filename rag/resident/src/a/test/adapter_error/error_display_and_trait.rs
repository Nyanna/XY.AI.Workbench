use crate::a::adapter_error::AdapterError::NotContiguous;
use std::error::Error;
use crate::a::adapter_error::AdapterError;
use std::boxed::Box;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_and_trait() {
    let e: Box<dyn Error> = Box::new(NotContiguous);
    assert!(! e.to_string().is_empty());
    assert!(AdapterError::UnknownKernel("x".into()).to_string().contains('x'));
}
