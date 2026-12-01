use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn slot_types_are_thread_safe() {
    fn check_send<T: Send>() {}
    fn check_send_sync<T: Send + Sync>() {}
    check_send::<CommunicationSlot>();
    check_send_sync::<SlotOutput>();
    check_send_sync::<SlotReport>();
    check_send_sync::<CompletionError>();
}
