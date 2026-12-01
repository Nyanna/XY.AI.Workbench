use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;

pub(crate) fn setupDoorbell() -> (Doorbell, DoorbellCell, DoorbellCell) {
    let c = DoorbellCell::new_local();
    let a = DoorbellCell::new_local();
    let (c2, a2) = (c.share(), a.share());
    (Doorbell::new(c, a), c2, a2)
}
