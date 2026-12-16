use crate::c::cpu_error::CpuError::IndexOpen;
use std::fs::remove_file;
use std::fs::write;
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
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn open_failures_are_not_cached() {
    let dir = TempDirCpu::new();
    let sub = sub();
    let id = IndexId::new("idx");
    let path = dir.file("index.parquet");
    write(&path, b"definitely not a parquet file").unwrap();
    sub.manager().attach(specCpu("idx", path.clone(), headerCpu(DIMCpu))).unwrap();
    let residency = sub.manager().residency(&id).unwrap();
    for _ in 0..2 {
        match sub.manager().index(&id) {
            Err(IndexOpen(text)) => {
                assert!(text.contains("index.parquet"), "{text}")
            }
            other => panic!("unexpected {:?}", other.map(| _ | ())),
        }
    }
    assert!(residency.read_direct(EntryId(1)).is_none());
    remove_file(&path).unwrap();
    let index = sub.manager().index(&id).unwrap();
    assert!(index.stamps().is_empty());
    assert!(residency.read_direct(EntryId(1)).is_some());
}
