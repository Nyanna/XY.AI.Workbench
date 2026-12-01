use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use crate::m::impl_communication_slot_complete::a::resolved_hit::ResolvedHit;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::events::events;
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
