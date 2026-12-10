use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_updates::MockUpdates;
use crate::d::residency_directory::ResidencyDirectory;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn poisoned_locks_are_taken_overCommunication() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.push_write(1, 1, 0);
    let updates = Arc::clone(&env.updates);
    let residency = Arc::clone(&env.residency);
    let _ = std::thread::spawn(move || {
            let _u = updates.lock().unwrap();
            let _r = residency.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert!(env.updates.is_poisoned());
    assert!(env.residency.is_poisoned());
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    assert_eq!(out.report.writes_applied, 1);
}
