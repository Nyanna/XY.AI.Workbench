use crate::a::projection_error::ProjectionError;
use std::convert::Into;
use std::option::Option::None;
use std::string::ToString;

#[test]
fn display_of_load_error_without_path() {
    let err = ProjectionError::Load {
        path: None,
        reason: "boom".into(),
    };
    assert_eq!(err.to_string(), "Load-Error: boom");
}
