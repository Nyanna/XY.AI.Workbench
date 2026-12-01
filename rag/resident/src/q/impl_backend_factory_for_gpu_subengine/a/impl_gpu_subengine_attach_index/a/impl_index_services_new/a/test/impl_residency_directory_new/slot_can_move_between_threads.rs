use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;

#[test]
fn slot_can_move_between_threads() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.push_write(1, 1, 0);
    let batch = env.batch();
    let mut slot = env.slot;
    let out = std::thread::spawn(move || slot.complete(&batch).unwrap()).join().unwrap();
    assert_eq!(out.report.writes_applied, 1);
}
