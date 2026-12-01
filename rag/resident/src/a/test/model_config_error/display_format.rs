use crate::a::model_config_error::ModelConfigError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn display_format() {
    let e = ModelConfigError::Incompatible {
        reason: "x".into(),
    };
    assert_eq!(e.to_string(), "inkompatible Modellkonfiguration: x");
}
