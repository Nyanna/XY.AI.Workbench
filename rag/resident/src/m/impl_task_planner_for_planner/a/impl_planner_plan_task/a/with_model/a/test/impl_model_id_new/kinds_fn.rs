use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn kinds(ops: &[PlannedOperation]) -> Vec<OperationKind> {
    ops.iter().map(PlannedOperation::kind).collect()
}
