use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlanError {
    NotStarted,
    UnknownModel { model: String },
    MissingPlanningCapability { kind: OperationKind, resource: ResourceKind },
    Expand(ExpandErrorExpander),
    Activation { subengine: String, reason: String },
    /// Cancelled or already claimed.
    TaskNotClaimable(ClaimErrorTask),
    /// The expander returned no operation at all.
    EmptyChain,
}

#[cfg(test)]
#[path = "test/plan_error.rs"]
mod tests;
