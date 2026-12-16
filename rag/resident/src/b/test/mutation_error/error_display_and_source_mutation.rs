use crate::a::access_error::AccessError::Backend;
use crate::b::mutation_error::MutationError::Access;
use crate::b::mutation_error::MutationError::Misaligned;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_and_sourceMutation() {
    let e = Misaligned {
        value: 5,
    };
    assert!(e.to_string().contains("0x5"));
    let a = Access(Backend("x".into()));
    assert!(std::error::Error::source(& a).is_some());
}
