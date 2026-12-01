use crate::e::gpu_write_ticket::GpuWriteTicket;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn gpu_write_ticket_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<GpuWriteTicket>();
}
