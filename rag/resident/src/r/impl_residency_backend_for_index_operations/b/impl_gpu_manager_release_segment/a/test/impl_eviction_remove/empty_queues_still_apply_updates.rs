use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::events::events;
use std::default::Default;
use std::string::ToString;

#[test]
fn empty_queues_still_apply_updates() {
    let mut env = EnvCommunication::attached(1);
    env.pend(4);
    env.pend(5);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    assert!(out.hits.is_empty());
    let expected = SlotReport {
        update_queue_depth: 2,
        updates_applied: 2,
        ..SlotReport::default()
    };
    assert_eq!(out.report, expected);
    assert_eq!(events(& env.log), vec!["snapshot".to_string(), "apply".to_string()]);
}
