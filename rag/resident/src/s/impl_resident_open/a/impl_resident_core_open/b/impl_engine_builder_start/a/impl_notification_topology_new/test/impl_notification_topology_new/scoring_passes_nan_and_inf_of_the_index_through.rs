use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::impl_cpu_manager_attach::a::cpu_index_spec::CpuIndexSpec;
use crate::i::cpu_manager::CpuManager;
use crate::l::impl_cpu_context_score::a::cpu_score_request::CpuScoreRequest;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::l::impl_cpu_context_score::a::cpu_scored::CpuScored;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::entry_id::EntryId;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::e::lane::Lane;
use crate::a::metric::Metric;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::mock_index_cpu::MockIndexCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::f16_bytes::f16_bytes;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::header_cpu::headerCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::inject::inject;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::request_cpu::requestCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::spec_cpu::specCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::convert::From;
use std::ops::Index;
use std::ops::IndexMut;
use std::path::PathBuf;

#[test]
fn scoring_passes_nan_and_inf_of_the_index_through() {
    let sub = sub();
    let id = IndexId::new("idx");
    sub.manager()
        .attach(specCpu("idx", PathBuf::from("/nonexistent/idx.parquet"), headerCpu(DIMCpu)))
        .unwrap();
    let mut with_nan = vec![1.0f32; DIMCpu];
    with_nan[2] = f32::NAN;
    let mut with_inf = vec![1.0f32; DIMCpu];
    with_inf[0] = f32::INFINITY;
    inject(
        &sub,
        &id,
        MockIndexCpu::new(vec![(1, f16_bytes(& with_nan)), (2, f16_bytes(& with_inf))]),
    );
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    let result = ctx
        .score(&requestCpu(&id, Metric::Dot, &vec![1.0; DIMCpu], &[EntryId(1), EntryId(2)]))
        .unwrap();
    assert!(result.scored[0].score.is_nan());
    assert_eq!(result.scored[1].score, f32::INFINITY);
}
