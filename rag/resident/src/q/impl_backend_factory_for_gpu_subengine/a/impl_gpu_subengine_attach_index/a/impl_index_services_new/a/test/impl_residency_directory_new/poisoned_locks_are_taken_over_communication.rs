use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::mock_updates::MockUpdates;
use crate::d::residency_directory::ResidencyDirectory;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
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
