use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use crate::i::manifest::Manifest;
use crate::c::queue_consumer::QueueConsumer;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::events::events;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::seg1::seg1;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn without_index_nothing_happens() {
    let mut env = EnvCommunication::new(1);
    env.bind(1, 0, 1, true);
    env.push_write(1, 1, 0);
    env.push_hit(seg1(0), 0.5);
    env.pend(1);
    let batch = env.batch();
    assert_eq!(env.slot.try_complete(& batch), Err(CompletionError::NoIndexAttached));
    assert_eq!(env.slot.complete(& batch), Err(CompletionError::NoIndexAttached));
    assert_eq!(env.slot.consumer.write_depth(), 1);
    assert_eq!(env.slot.consumer.hit_depth(), 1);
    assert!(events(& env.log).is_empty());
    env.slot.attach_index(env.index.clone());
    env.slot.detach_index();
    assert_eq!(env.slot.complete(& batch), Err(CompletionError::NoIndexAttached));
}
