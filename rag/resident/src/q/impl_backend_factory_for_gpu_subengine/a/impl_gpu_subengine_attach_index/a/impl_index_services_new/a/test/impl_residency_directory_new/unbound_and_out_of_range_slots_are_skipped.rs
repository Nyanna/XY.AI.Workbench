use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::events::events;
use std::iter::Iterator;

#[test]
fn unbound_and_out_of_range_slots_are_skipped() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.push_write(5, 1, 3);
    env.push_write(6, 1, 99);
    env.push_write(1, 1, 0);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    let r = &out.report;
    assert_eq!((r.writes_applied, r.writes_skipped, r.writes_deferred), (1, 2, 0));
    assert_eq!(r.progress_bytes, 2 + SLOT_BYTESCommunication);
    assert_eq!(events(& env.log).iter().filter(| e | e.starts_with("read")).count(), 1);
}
