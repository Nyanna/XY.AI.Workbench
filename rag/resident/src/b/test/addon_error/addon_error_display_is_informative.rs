use crate::b::addon_error::AddonError;
use crate::a::stage_addons::StageAddons;
use std::string::ToString;
use crate::a::stage_addons::StageAddons::Rerank;
use crate::b::addon_error::AddonError::TaskFailed;

#[test]
fn addon_error_display_is_informative() {
    let e = TaskFailed {
        stage: Rerank,
        message: "x".to_string(),
    };
    assert!(e.to_string().contains("Rerank"));
    assert!(AddonError::NoQueryVectors.to_string().contains("no query vectors"));
}
