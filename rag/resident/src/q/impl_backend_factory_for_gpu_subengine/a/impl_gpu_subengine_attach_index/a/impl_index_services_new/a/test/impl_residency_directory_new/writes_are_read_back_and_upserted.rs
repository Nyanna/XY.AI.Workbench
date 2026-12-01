use crate::a::addr::Addr;
use crate::l::communication_slot::CommunicationSlot;
use crate::a::completion_error::CompletionError;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::d::index::Index;
use crate::i::manifest::Manifest;
use crate::b::payload_index::PayloadIndex;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg2_base::SEG2_BASE;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use crate::a::shared_bytes::SharedBytes;
use crate::m::impl_communication_slot_complete::c::slot_output::SlotOutput;
use crate::m::impl_communication_slot_complete::b::slot_report::SlotReport;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::events::events;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::fill_for::fill_for;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::read_event::read_event;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::seg1::seg1;
use std::iter::Iterator;
use std::ops::Deref;
use std::string::ToString;

#[test]
fn writes_are_read_back_and_upserted() {
    let mut env = EnvCommunication::attached(1);
    env.bind(1, 0, 1, true);
    env.bind(2, 1, 2, true);
    env.seed(1, b"meta");
    env.push_write(1, 1, 0);
    env.push_write(2, 2, 1);
    let batch = env.batch();
    let out = env.slot.complete(&batch).unwrap();
    let r = &out.report;
    assert_eq!((r.writes_applied, r.writes_skipped, r.writes_failed), (2, 0, 0));
    assert_eq!(r.writes_deferred, 0);
    assert_eq!(r.progress_bytes, 2 * SLOT_BYTESCommunication);
    assert_eq!(r.write_queue_depth, 2);
    assert!(! r.retried_after_stale_mapping);
    assert_eq!(r.reclaimed, 0);
    let p1 = env.index.read(EntryId(1));
    assert_eq!(p1.vector.len(), SLOT_BYTESCommunication as usize);
    assert!(p1.vector.iter().all(|& b | b == fill_for(Addr(seg1(0)))));
    assert_eq!(&* p1.meta, b"meta");
    let p2 = env.index.read(EntryId(2));
    assert!(p2.vector.iter().all(|& b | b == fill_for(Addr(SEG2_BASE + SLOT_BYTESCommunication))));
    for id in [1u64, 2] {
        let stamp = env.index.stamp(EntryId(id)).unwrap();
        let known = env.residency.lock().unwrap().get(EntryId(id)).unwrap().stamp;
        assert_eq!(known, stamp);
    }
    assert_eq!(
        events(& env.log), vec!["snapshot".to_string(), read_event(seg1(0)),
                                read_event(SEG2_BASE + SLOT_BYTESCommunication), "apply".to_string(),]
    );
}
