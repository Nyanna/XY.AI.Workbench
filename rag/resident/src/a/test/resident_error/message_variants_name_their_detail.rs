use crate::a::resident_error::ResidentError;
use std::convert::Into;
use std::string::ToString;
use crate::a::resident_error::ResidentError::Config;
use crate::a::resident_error::ResidentError::Device;
use crate::a::resident_error::ResidentError::Engine;
use crate::a::resident_error::ResidentError::Index;
use crate::a::resident_error::ResidentError::Model;
use crate::a::resident_error::ResidentError::Task;

#[test]
fn message_variants_name_their_detail() {
    let cases = [
        (Config("cfg-detail".into()), "configuration", "cfg-detail"),
        (Model("model-detail".into()), "model", "model-detail"),
        (Engine("engine-detail".into()), "engine", "engine-detail"),
        (Device("device-detail".into()), "device", "device-detail"),
        (Index("index-detail".into()), "index", "index-detail"),
        (Task("task-detail".into()), "task", "task-detail"),
    ];
    for (error, category, detail) in cases {
        let text = error.to_string();
        assert!(text.contains(category), "{text}");
        assert!(text.contains(detail), "{text}");
    }
}
