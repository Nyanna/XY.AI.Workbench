use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::string::ToString;
use crate::b::expand_error_expander::ExpandErrorExpander::UnknownModel;

#[test]
fn error_messagesPlanner() {
    assert_eq!(PlanError::NotStarted.to_string(), "Planner nicht gestartet");
    assert_eq!(
        PlanError::UnknownModel { model : "m".to_string() } .to_string(),
        "unbekanntes Modell: m"
    );
    assert_eq!(
        PlanError::MissingPlanningCapability { kind : OperationKind::Embedding, resource
        : ResourceKind::Encoder, } .to_string(),
        "fehlende Planungs-Capability: Embedding (Encoder)"
    );
    assert_eq!(
        PlanError::Activation { subengine : "gpu".to_string(), reason : "boom"
        .to_string() } .to_string(), "Subengine gpu nicht aktivierbar: boom"
    );
    assert_eq!(
        PlanError::TaskNotClaimable(ClaimErrorTask::Cancelled).to_string(),
        "Task nicht beanspruchbar: Cancelled"
    );
    let inner = UnknownModel {
        model: "m".to_string(),
    };
    assert_eq!(PlanError::Expand(inner.clone()).to_string(), inner.to_string());
}
