use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::h::view::View;
use crate::c::plan_error::PlanError::MissingPlanningCapability;
use std::result::Result;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn queue_for(view: &View, op: &PlannedOperation) -> Result<QueueKind, PlanError> {
        view.assign(op.resource())
            .ok_or(MissingPlanningCapability {
                kind: op.kind(),
                resource: op.resource().kind(),
            })
    }
}
