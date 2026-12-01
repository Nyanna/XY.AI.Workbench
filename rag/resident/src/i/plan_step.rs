use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use std::clone::Clone;

#[derive(Clone, Debug)]
pub(crate) struct PlanStep {
    pub(crate) meta: OpMeta,
    pub(crate) planned: PlannedOperation,
}
