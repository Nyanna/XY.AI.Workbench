use crate::c::capability_set::CapabilitySet;
use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::h::planned_operation::PlannedOperation;
use crate::b::scorer_choice::ScorerChoice;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::option::Option::None;
use std::result::Result::Err;
use std::string::ToString;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;
use crate::g::task_spec::TaskSpec::Other;

#[test]
fn check_order_kind_then_model_then_top_k_then_scorer() {
    let empty = ModelDescriptors::new();
    let foreign = Other {
        kind: "x".to_string(),
    };
    assert!(
        matches!(expand(& foreign, & empty, & CapabilitySet::new(), None),
        Err(ExpandErrorExpander::ForeignTaskKind { .. }))
    );
    let bad = similarity(CrossEncoder("nope".to_string()), 0);
    assert!(
        matches!(expand(& bad, & empty, & CapabilitySet::new(), None),
        Err(ExpandErrorExpander::UnknownModel { .. }))
    );
    assert_eq!(
        expand(& bad, & models(), & CapabilitySet::new(), None).unwrap_err(),
        ExpandErrorExpander::Config(ConfigError::ZeroTopK)
    );
}
