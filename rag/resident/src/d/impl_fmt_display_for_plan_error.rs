use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::a::resource_kind::ResourceKind;
use std::fmt;
use crate::c::plan_error::PlanError::Activation;
use crate::c::plan_error::PlanError::EmptyChain;
use crate::c::plan_error::PlanError::Expand;
use crate::c::plan_error::PlanError::MissingPlanningCapability;
use crate::c::plan_error::PlanError::NotStarted;
use crate::c::plan_error::PlanError::TaskNotClaimable;
use crate::c::plan_error::PlanError::UnknownModel;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for PlanError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NotStarted => write!(f, "Planner nicht gestartet"),
            UnknownModel { model } => write!(f, "unbekanntes Modell: {model}"),
            MissingPlanningCapability { kind, resource } => {
                write!(f, "fehlende Planungs-Capability: {kind:?} ({resource:?})")
            }
            Expand(e) => write!(f, "{e}"),
            Activation { subengine, reason } => {
                write!(f, "Subengine {subengine} nicht aktivierbar: {reason}")
            }
            TaskNotClaimable(e) => {
                write!(f, "Task nicht beanspruchbar: {e:?}")
            }
            EmptyChain => write!(f, "leere Operationskette"),
        }
    }
}
