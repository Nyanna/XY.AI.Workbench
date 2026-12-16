use crate::a::resident_error::ResidentError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn message_variants_name_their_detail() {
    let cases = [
        (ResidentError::Config("cfg-detail".into()), "configuration", "cfg-detail"),
        (ResidentError::Model("model-detail".into()), "model", "model-detail"),
        (ResidentError::Engine("engine-detail".into()), "engine", "engine-detail"),
        (ResidentError::Device("device-detail".into()), "device", "device-detail"),
        (ResidentError::Index("index-detail".into()), "index", "index-detail"),
        (ResidentError::Task("task-detail".into()), "task", "task-detail"),
    ];
    for (error, category, detail) in cases {
        let text = error.to_string();
        assert!(text.contains(category), "{text}");
        assert!(text.contains(detail), "{text}");
    }
}
