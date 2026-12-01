use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::i::manifest::Manifest;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
use crate::a::stamp::Stamp;

#[test]
fn assignment_decides_the_entry() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.push_write(99, 1, 0);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    assert_eq!(out.report.writes_applied, 1);
    assert!(env.index.stamp(EntryId(1)).is_some());
    assert!(env.index.stamp(EntryId(99)).is_none());
}
