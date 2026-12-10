use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::events::events;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::seg1::seg1;
use std::ops::Index;
use std::string::ToString;

#[test]
fn current_batch_is_not_stale_and_does_not_reclaim() {
    let mut env = EnvCommunication::attached(2);
    env.bind(1, 0, 1, true);
    env.seed(1, b"");
    env.push_hit(seg1(0) + 16, 0.5);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    assert!(! out.report.retried_after_stale_mapping);
    assert_eq!(out.report.reclaimed, 0);
    assert!(! out.hits[0].stale);
    assert!(! events(& env.log).contains(& "lock_structure".to_string()));
}
