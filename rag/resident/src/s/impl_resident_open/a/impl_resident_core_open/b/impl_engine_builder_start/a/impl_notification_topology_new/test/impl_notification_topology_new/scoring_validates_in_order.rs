use std::fs::write;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::impl_cpu_manager_attach::a::cpu_index_spec::CpuIndexSpec;
use crate::i::cpu_manager::CpuManager;
use crate::l::impl_cpu_context_score::a::cpu_score_request::CpuScoreRequest;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::entry_id::EntryId;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::e::lane::Lane;
use crate::a::metric::Metric;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::attached_cpu::attachedCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::header_cpu::headerCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::request_cpu::requestCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::spec_cpu::specCpu;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn scoring_validates_in_order() {
    let rows = vec![(1, vec![0.5; DIMCpu])];
    let (_dir, sub, id) = attachedCpu(&rows);
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    let unknown = IndexId::new("nope");
    let query = vec![1.0f32; DIMCpu];
    let entries = [EntryId(1)];
    assert!(
        matches!(ctx.score(& requestCpu(& unknown, Metric::Dot, & [], & entries)),
        Err(CpuError::UnknownIndex(_)))
    );
    assert!(
        matches!(ctx.score(& requestCpu(& id, Metric::Dot, & [], & entries)),
        Err(CpuError::QueryDimMismatch { query : 0, row_bytes }) if row_bytes == DIMCpu * 2)
    );
    assert!(
        matches!(ctx.score(& requestCpu(& id, Metric::Dot, & query[..DIMCpu - 1], & entries)),
        Err(CpuError::QueryDimMismatch { query, .. }) if query == DIMCpu - 1)
    );
    assert!(ctx.score(& requestCpu(& id, Metric::Dot, & query, & entries)).is_ok());
    let dir = TempDirCpu::new();
    let broken = dir.file("broken.parquet");
    write(&broken, b"garbage").unwrap();
    sub.manager().attach(specCpu("broken", broken, headerCpu(DIMCpu))).unwrap();
    assert!(
        matches!(ctx.score(& requestCpu(& IndexId::new("broken"), Metric::Dot, & [], &
        entries)), Err(CpuError::IndexOpen(_)))
    );
}
