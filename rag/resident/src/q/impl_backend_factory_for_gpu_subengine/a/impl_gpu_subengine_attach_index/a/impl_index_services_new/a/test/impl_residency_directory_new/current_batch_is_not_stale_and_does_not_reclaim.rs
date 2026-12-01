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
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1::seg1;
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
