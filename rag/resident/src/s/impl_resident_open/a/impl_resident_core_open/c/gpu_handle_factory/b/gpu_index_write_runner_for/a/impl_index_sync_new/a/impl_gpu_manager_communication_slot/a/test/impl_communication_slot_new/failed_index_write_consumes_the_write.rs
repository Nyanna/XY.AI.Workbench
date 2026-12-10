use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use crate::i::manifest::Manifest;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::a::stamp::Stamp;

#[test]
fn failed_index_write_consumes_the_write() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.bind(1, 1, 2, true);
    env.index.failing.lock().unwrap().insert(EntryId(1));
    env.push_write(1, 1, 0);
    env.push_write(2, 1, 1);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    let r = &out.report;
    assert_eq!((r.writes_applied, r.writes_failed, r.writes_deferred), (1, 1, 0));
    assert_eq!(r.progress_bytes, 2 * SLOT_BYTESCommunication);
    assert_eq!(env.slot.deferred_len(), 0);
    let known = env.residency.lock().unwrap().get(EntryId(1)).unwrap().stamp;
    assert_eq!(known, Stamp(1));
}
