use crate::a::access_error::AccessError;
use crate::b::mutation_error::MutationError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_and_sourceMutation() {
    let e = MutationError::Misaligned {
        value: 5,
    };
    assert!(e.to_string().contains("0x5"));
    let a = MutationError::Access(AccessError::Backend("x".into()));
    assert!(std::error::Error::source(& a).is_some());
}
