use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use std::sync::atomic::Ordering;

pub(crate) fn doorbell_with_gap(completed: u64, acked: u64) -> Doorbell {
    let c = DoorbellCell::new_local();
    let a = DoorbellCell::new_local();
    c.test_store(completed, Ordering::Release);
    a.test_store(acked, Ordering::Release);
    Doorbell::new(c, a)
}
