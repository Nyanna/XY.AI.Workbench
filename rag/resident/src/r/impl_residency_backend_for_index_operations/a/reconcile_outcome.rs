use crate::b::reconciliation::Reconciliation;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReconcileOutcome {
    pub(crate) reconciliation: Reconciliation,
    pub(crate) queued_unbinds: usize,
    pub(crate) reloaded: usize,
    pub(crate) skipped_pending: usize,
    pub(crate) failed: usize,
}
