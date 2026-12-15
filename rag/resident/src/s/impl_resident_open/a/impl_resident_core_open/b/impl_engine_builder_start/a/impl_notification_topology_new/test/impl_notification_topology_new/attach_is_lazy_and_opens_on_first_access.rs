use crate::k::cpu_context::CpuContext;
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
use crate::e::lane::Lane;
use crate::b::payload_index::PayloadIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::header_cpu::headerCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::spec_cpu::specCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn attach_is_lazy_and_opens_on_first_access() {
    let dir = TempDirCpu::new();
    let sub = sub();
    let id = IndexId::new("idx");
    let path = dir.file("index.parquet");
    sub.manager().attach(specCpu("idx", path.clone(), headerCpu(DIMCpu))).unwrap();
    assert!(
        matches!(sub.manager().attach(specCpu("idx", path.clone(), headerCpu(DIMCpu))),
        Err(CpuError::AlreadyAttached(ref i)) if * i == id)
    );
    assert!(! path.exists());
    let residency = sub.manager().residency(&id).unwrap();
    assert!(residency.read_direct(EntryId(1)).is_none());
    assert!(sub.manager().residency(& IndexId::new("nope")).is_none());
    assert!(
        matches!(sub.manager().index(& IndexId::new("nope")),
        Err(CpuError::UnknownIndex(_)))
    );
    let first = sub.manager().index(&id).unwrap();
    let second = sub.manager().index(&id).unwrap();
    assert!(Arc::ptr_eq(& first, & second));
    assert_eq!(first.read(EntryId(1)), PayloadIndex::default());
    assert!(residency.read_direct(EntryId(1)).is_some());
    let ctx_lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &ctx_lane);
    assert!(Arc::ptr_eq(& ctx.index(& id).unwrap(), & first));
}
