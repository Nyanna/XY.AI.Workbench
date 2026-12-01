use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::m::impl_communication_slot_complete::a::defer_reason::DeferReason;
use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::i::manifest::Manifest;
use crate::m::impl_communication_slot_complete::a::resolved_hit::ResolvedHit;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::entry_communication::entryCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1::seg1;
use std::option::Option::Some;

#[test]
fn unmapped_address_defers_rest_but_hits_and_updates_still_run() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.bind(1, 1, 2, true);
    env.seed(1, b"");
    env.push_write(1, 1, 0);
    env.push_write(9, 77, 0);
    env.push_write(2, 1, 1);
    env.push_hit(seg1(0) + 16, 0.25);
    env.pend(2);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    let r = &out.report;
    assert_eq!(r.writes_applied, 1);
    assert_eq!(r.writes_deferred, 2);
    assert_eq!(env.slot.deferred_len(), 2);
    assert_eq!(
        r.defer_reason, Some(DeferReason::UnmappedAddress(EmbeddingWrite { entry :
        EntryId(9), segment : SegmentId(77), slot : SlotKernel(0), }))
    );
    assert_eq!(out.hits.len(), 1);
    assert_eq!(out.hits[0].entry, entryCommunication(1));
    assert_eq!(out.hits[0].score, 0.25);
    assert_eq!(r.updates_applied, 1);
    let out = env.slot.complete(&batch).unwrap();
    assert_eq!(out.report.writes_applied, 0);
    assert_eq!(out.report.writes_deferred, 2);
    assert_eq!(env.slot.deferred_len(), 2);
    assert!(env.index.stamp(EntryId(2)).is_none());
}
