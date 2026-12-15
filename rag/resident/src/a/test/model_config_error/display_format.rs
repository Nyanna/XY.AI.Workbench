use crate::a::model_config_error::ModelConfigError;
use std::convert::Into;
use std::string::ToString;
use crate::a::model_config_error::ModelConfigError::Incompatible;

#[test]
fn display_format() {
    let e = Incompatible {
        reason: "x".into(),
    };
    assert_eq!(e.to_string(), "inkompatible Modellkonfiguration: x");
}
