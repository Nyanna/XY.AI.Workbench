use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::defer_reason::DeferReason;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_readback::MockReadback;
use crate::a::readback_error::ReadbackError;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::b::slot_output::SlotOutput;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::events::events;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::read_event::read_event;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::seg1::seg1;
use std::convert::Into;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::String;
use std::vec::Vec;

#[test]
fn readback_error_defers_and_recovers_in_order() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.bind(1, 1, 2, true);
    env.bind(1, 2, 3, true);
    env.fail_readback(seg1(0));
    env.push_write(1, 1, 0);
    env.push_write(2, 1, 1);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    assert_eq!(out.report.writes_applied, 0);
    assert_eq!(out.report.writes_deferred, 2);
    assert_eq!(
        out.report.defer_reason, Some(DeferReason::Readback(ReadbackError("boom"
        .into())))
    );
    assert!(env.index.stamp(EntryId(1)).is_none());
    env.readback.failing.lock().unwrap().clear();
    env.log.lock().unwrap().clear();
    env.push_write(3, 1, 2);
    let out = env.slot.complete(&batch).unwrap();
    assert_eq!(out.report.writes_applied, 3);
    assert_eq!(out.report.writes_deferred, 0);
    assert_eq!(out.report.defer_reason, None);
    assert_eq!(env.slot.deferred_len(), 0);
    let reads: Vec<String> = events(&env.log)
        .into_iter()
        .filter(|e| e.starts_with("read"))
        .collect();
    assert_eq!(
        reads, vec![read_event(seg1(0)), read_event(seg1(1)), read_event(seg1(2))]
    );
}
