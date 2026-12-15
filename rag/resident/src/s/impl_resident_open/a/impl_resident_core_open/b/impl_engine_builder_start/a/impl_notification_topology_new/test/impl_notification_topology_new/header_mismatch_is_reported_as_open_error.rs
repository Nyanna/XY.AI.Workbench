use crate::c::cpu_error::CpuError;
use crate::j::impl_cpu_manager_attach::a::cpu_index_spec::CpuIndexSpec;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::header_cpu::headerCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::spec_cpu::specCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::write_index::write_index;
use std::result::Result::Err;

#[test]
fn header_mismatch_is_reported_as_open_error() {
    let dir = TempDirCpu::new();
    let path = dir.file("index.parquet");
    write_index(&path, &headerCpu(DIMCpu), &[(1, vec![0.5; DIMCpu])]);
    let sub = sub();
    sub.manager().attach(specCpu("idx", path, headerCpu(DIMCpu * 2))).unwrap();
    assert!(
        matches!(sub.manager().index(& IndexId::new("idx")), Err(CpuError::IndexOpen(_)))
    );
}
