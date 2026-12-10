use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use crate::i::manifest::Manifest;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;

#[test]
fn every_write_is_accounted_for() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.bind(1, 1, 2, true);
    env.bind(1, 2, 3, true);
    env.index.failing.lock().unwrap().insert(EntryId(2));
    env.push_write(1, 1, 0);
    env.push_write(0, 1, 3);
    env.push_write(2, 1, 1);
    env.push_write(8, 55, 0);
    env.push_write(3, 1, 2);
    let batch = env.batch();
    let r = env.slot.complete(&batch).unwrap().report;
    assert_eq!(r.writes_applied, 1);
    assert_eq!(r.writes_skipped, 1);
    assert_eq!(r.writes_failed, 1);
    assert_eq!(r.writes_deferred, 2);
    assert_eq!(
        r.writes_applied + r.writes_skipped + r.writes_failed + r.writes_deferred, 5
    );
    assert_eq!(env.slot.deferred_len(), r.writes_deferred);
}
