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
use std::clone::Clone;
use std::convert::From;
use std::iter::Iterator;
use std::path::PathBuf;

#[test]
fn malformed_and_absent_entries_are_separated() {
    let sub = sub();
    let id = IndexId::new("idx");
    sub.manager()
        .attach(specCpu("idx", PathBuf::from("/nonexistent/idx.parquet"), headerCpu(DIMCpu)))
        .unwrap();
    let good = f16_bytes(&vec![1.0; DIMCpu]);
    inject(
        &sub,
        &id,
        MockIndexCpu::new(
            vec![
                (1, good.clone()), (2, vec![0u8; 3]), (3, good.iter().chain(& [0u8, 0u8])
                .copied().collect()), (4, good.clone()),
            ],
        ),
    );
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    let entries = [EntryId(2), EntryId(1), EntryId(5), EntryId(3), EntryId(4)];
    let result = ctx
        .score(&requestCpu(&id, Metric::Dot, &vec![1.0; DIMCpu], &entries))
        .unwrap();
    assert_eq!(result.malformed, vec![EntryId(2), EntryId(3)]);
    assert_eq!(result.absent, vec![EntryId(5)]);
    assert_eq!(
        result.scored, vec![CpuScored { entry : EntryId(1), score : DIMCpu as f32 },
                            CpuScored { entry : EntryId(4), score : DIMCpu as f32 },]
    );
}
