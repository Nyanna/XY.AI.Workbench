use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use std::option::Option::None;
use std::string::ToString;
use crate::g::task_spec::TaskSpec::Other;

#[test]
fn foreign_task_kind() {
    let spec = Other {
        kind: "Rerank".to_string(),
    };
    let err = expand(&spec, &models(), &CapabilitySet::new(), None).unwrap_err();
    assert_eq!(
        err, ExpandErrorExpander::ForeignTaskKind { expected : "Embedding/Similarity"
        .to_string(), got : "Rerank".to_string() }
    );
    assert_eq!(
        err.to_string(),
        "fremde Task-Art: erwartet Embedding/Similarity, erhalten Rerank"
    );
}
