use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;

impl Doorbell {
    pub(crate) fn new(completed: DoorbellCell, acked: DoorbellCell) -> Doorbell {
        Doorbell { completed, acked }
    }
}
