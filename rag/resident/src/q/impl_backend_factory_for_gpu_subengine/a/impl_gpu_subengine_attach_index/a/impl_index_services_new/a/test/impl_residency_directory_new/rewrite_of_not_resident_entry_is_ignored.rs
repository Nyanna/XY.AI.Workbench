use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;

#[test]
fn rewrite_of_not_resident_entry_is_ignored() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.residency.lock().unwrap().remove(EntryId(1));
    env.push_write(1, 1, 0);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    assert_eq!(out.report.writes_applied, 1);
    assert!(env.residency.lock().unwrap().get(EntryId(1)).is_none());
}
