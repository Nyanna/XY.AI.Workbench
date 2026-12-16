use crate::c::weight_error::WeightError::InvalidFormat;
use crate::c::weight_error::WeightError;
use std::convert::From;
use std::convert::Into;
use std::path::PathBuf;
use std::string::ToString;

#[test]
fn display_mentions_path_and_name() {
    let e = InvalidFormat {
        path: PathBuf::from("/x/y.safetensors"),
        reason: "boom".into(),
    };
    let s = e.to_string();
    assert!(s.contains("/x/y.safetensors") && s.contains("boom"));
    assert!(WeightError::NotFound { name : "w1".into() } .to_string().contains("w1"));
}
