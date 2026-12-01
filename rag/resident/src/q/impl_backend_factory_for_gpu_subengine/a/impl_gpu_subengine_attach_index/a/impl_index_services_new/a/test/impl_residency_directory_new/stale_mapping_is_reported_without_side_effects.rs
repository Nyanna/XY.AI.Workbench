use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::mock_updates::MockUpdates;
use crate::c::queue_consumer::QueueConsumer;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::a::stamp::Stamp;
use crate::e::update_applier::UpdateApplier;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::events::events;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1::seg1;
use std::clone::Clone;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn stale_mapping_is_reported_without_side_effects() {
    let mut env = EnvCommunication::attached(2);
    env.bind(1, 0, 1, true);
    env.push_write(1, 1, 0);
    env.push_hit(seg1(0) + 16, 0.5);
    env.pend(1);
    let older = Arc::clone(&env.manifests[0]);
    assert_eq!(env.slot.try_complete(& older), Err(CompletionError::StaleMapping));
    assert_eq!(events(& env.log), vec!["snapshot".to_string()]);
    assert_eq!(env.slot.consumer.write_depth(), 1);
    assert_eq!(env.slot.consumer.hit_depth(), 1);
    assert_eq!(env.updates.lock().unwrap().depth(), 1);
    assert!(env.index.stamp(EntryId(1)).is_none());
}
