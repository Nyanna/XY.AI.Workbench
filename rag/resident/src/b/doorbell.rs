use crate::a::doorbell_cell::DoorbellCell;

/// Host side of the doorbell.
pub(crate) struct Doorbell {
    pub(crate) completed: DoorbellCell,
    pub(crate) acked: DoorbellCell,
}
