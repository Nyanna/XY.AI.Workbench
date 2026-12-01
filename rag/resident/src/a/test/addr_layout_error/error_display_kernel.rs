use crate::a::addr_layout_error::AddrLayoutError;
use std::string::ToString;

#[test]
fn error_displayKernel() {
    assert!(! AddrLayoutError::Overlap.to_string().is_empty());
    assert!(
        AddrLayoutError::CountMismatch { expected : 1, got : 2 } .to_string()
        .contains('2')
    );
}
