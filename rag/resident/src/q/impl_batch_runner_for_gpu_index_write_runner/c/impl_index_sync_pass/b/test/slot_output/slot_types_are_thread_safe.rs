use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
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
