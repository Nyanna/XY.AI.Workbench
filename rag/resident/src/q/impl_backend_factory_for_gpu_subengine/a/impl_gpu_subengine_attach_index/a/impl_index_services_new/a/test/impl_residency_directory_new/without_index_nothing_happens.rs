use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::i::manifest::Manifest;
use crate::c::queue_consumer::QueueConsumer;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::events::events;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1::seg1;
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
