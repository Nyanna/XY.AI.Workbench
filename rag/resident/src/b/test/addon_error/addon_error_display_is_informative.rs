use crate::b::addon_error::AddonError;
use crate::b::addon_error::AddonError::TaskFailed;
use crate::a::stage_addons::StageAddons::Rerank;
use std::string::ToString;

#[test]
fn addon_error_display_is_informative() {
    let e = TaskFailed {
        stage: Rerank,
        message: "x".to_string(),
    };
    assert!(e.to_string().contains("Rerank"));
    assert!(AddonError::NoQueryVectors.to_string().contains("no query vectors"));
}
