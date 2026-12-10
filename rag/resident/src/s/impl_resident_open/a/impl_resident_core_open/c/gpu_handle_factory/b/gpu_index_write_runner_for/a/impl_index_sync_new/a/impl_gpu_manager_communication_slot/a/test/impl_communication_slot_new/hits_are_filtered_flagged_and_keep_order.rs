use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::entry_communication::entryCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::seg1::seg1;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn hits_are_filtered_flagged_and_keep_order() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.bind(1, 1, 2, true);
    env.bind(1, 2, 3, true);
    env.seed(1, b"");
    env.seed(3, b"");
    env.pend(3);
    env.push_hit(seg1(2) + 16, 0.3);
    env.push_hit(seg1(0) + 16, 0.9);
    env.push_hit(seg1(1) + 16, 0.8);
    env.push_hit(0x90000, 0.7);
    env.push_hit(seg1(2) + 16, 0.1);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    let seen: Vec<(EntryRef, f32, bool)> = out
        .hits
        .iter()
        .map(|h| (h.entry, h.score, h.stale))
        .collect();
    assert_eq!(
        seen, vec![(entryCommunication(3), 0.3, true), (entryCommunication(1), 0.9, false), (entryCommunication(3), 0.1, true)]
    );
    let r = &out.report;
    assert_eq!(r.hits_resolved, 3);
    assert_eq!(r.hits_discarded, 2);
    assert_eq!(r.hits_stale, 2);
    assert_eq!(r.hit_queue_depth, 5);
    assert_eq!(r.update_queue_depth, 1);
    assert_eq!(r.updates_applied, 1);
}
