use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::reclaimed::RECLAIMED;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::events::events;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::read_event::read_event;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::seg1::seg1;
use std::clone::Clone;
use std::ops::Index;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn complete_repeats_under_structure_lock() {
    let mut env = EnvCommunication::attached(2);
    env.bind(1, 0, 1, true);
    env.seed(1, b"");
    env.push_write(1, 1, 0);
    env.push_hit(seg1(0) + 16, 0.5);
    let older = Arc::clone(&env.manifests[0]);
    let out = env.slot.complete(&older).unwrap();
    let r = &out.report;
    assert!(r.retried_after_stale_mapping);
    assert_eq!(r.reclaimed, RECLAIMED);
    assert_eq!(r.writes_applied, 1);
    assert_eq!(out.hits.len(), 1);
    assert!(out.hits[0].stale);
    assert_eq!(r.hits_stale, 1);
    assert_eq!(
        events(& env.log), vec!["snapshot".to_string(), "lock_structure".to_string(),
        "snapshot".to_string(), read_event(seg1(0)), "apply".to_string(),
        "unlock_structure".to_string(), "reclaim".to_string(),]
    );
}
