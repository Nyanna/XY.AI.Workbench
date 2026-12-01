use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::a::resource_kind::ResourceKind;
use std::fmt;

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::NotStarted => write!(f, "Planner nicht gestartet"),
            PlanError::UnknownModel { model } => write!(f, "unbekanntes Modell: {model}"),
            PlanError::MissingPlanningCapability { kind, resource } => {
                write!(f, "fehlende Planungs-Capability: {kind:?} ({resource:?})")
            }
            PlanError::Expand(e) => write!(f, "{e}"),
            PlanError::Activation { subengine, reason } => {
                write!(f, "Subengine {subengine} nicht aktivierbar: {reason}")
            }
            PlanError::TaskNotClaimable(e) => {
                write!(f, "Task nicht beanspruchbar: {e:?}")
            }
            PlanError::EmptyChain => write!(f, "leere Operationskette"),
        }
    }
}
