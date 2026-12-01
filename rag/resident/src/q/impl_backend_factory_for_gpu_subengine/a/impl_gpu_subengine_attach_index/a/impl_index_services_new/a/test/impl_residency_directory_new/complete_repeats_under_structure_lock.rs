use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::reclaimed::RECLAIMED;
use crate::m::impl_communication_slot_complete::a::resolved_hit::ResolvedHit;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::events::events;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::read_event::read_event;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1::seg1;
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
