use crate::c::cpu_error::CpuError;
use crate::j::impl_cpu_manager_attach::a::cpu_index_spec::CpuIndexSpec;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::g::index_residency::IndexResidency;
use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::header_cpu::headerCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::spec_cpu::specCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::write_index::write_index;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::Barrier;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_first_access_shares_one_index_instance() {
    let dir = TempDirCpu::new();
    let path = dir.file("index.parquet");
    let rows: Vec<(u64, Vec<f32>)> = (1..=20)
        .map(|i| (i, vec![i as f32 / 20.0; DIMCpu]))
        .collect();
    write_index(&path, &headerCpu(DIMCpu), &rows);
    let sub = sub();
    let id = IndexId::new("idx");
    sub.manager().attach(specCpu("idx", path, headerCpu(DIMCpu))).unwrap();
    let barrier = Arc::new(Barrier::new(8));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let (sub, id, barrier) = (
                Arc::clone(&sub),
                id.clone(),
                Arc::clone(&barrier),
            );
            thread::spawn(move || {
                barrier.wait();
                sub.manager().index(&id).unwrap()
            })
        })
        .collect();
    let indexes: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(indexes.iter().all(| i | Arc::ptr_eq(i, & indexes[0])));
    assert_eq!(indexes[0].stamps().len(), 20);
    let from_residency = sub
        .manager()
        .residency(&id)
        .unwrap()
        .read_direct(EntryId(3))
        .unwrap();
    assert_eq!(from_residency, indexes[0].read(EntryId(3)));
}
