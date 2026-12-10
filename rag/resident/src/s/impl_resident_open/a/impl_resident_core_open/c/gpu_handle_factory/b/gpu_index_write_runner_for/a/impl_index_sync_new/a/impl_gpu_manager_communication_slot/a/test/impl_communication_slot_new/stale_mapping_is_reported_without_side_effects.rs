use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_updates::MockUpdates;
use crate::c::queue_consumer::QueueConsumer;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::a::stamp::Stamp;
use crate::e::update_applier::UpdateApplier;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::events::events;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::seg1::seg1;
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
