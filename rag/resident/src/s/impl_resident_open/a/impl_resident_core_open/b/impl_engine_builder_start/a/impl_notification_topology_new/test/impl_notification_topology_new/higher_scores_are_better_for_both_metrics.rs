use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::l::impl_cpu_context_score::a::cpu_score_request::CpuScoreRequest;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::l::impl_cpu_context_score::a::cpu_scored::CpuScored;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dim_cpu::DIMCpu;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::e::lane::Lane;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::attached_cpu::attachedCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::request_cpu::requestCpu;
use crate::a::metric::Metric::Dot;
use crate::a::metric::Metric::NegL2Sq;
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn higher_scores_are_better_for_both_metrics() {
    let rows = vec![(1, vec![1.0; DIMCpu]), (2, vec![0.0; DIMCpu]), (3, vec![- 1.0; DIMCpu])];
    let (_dir, sub, id) = attachedCpu(&rows);
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    let query = vec![1.0f32; DIMCpu];
    let entries = [EntryId(1), EntryId(2), EntryId(3)];
    let by = |metric| -> Vec<f32> {
        ctx.score(&requestCpu(&id, metric, &query, &entries))
            .unwrap()
            .scored
            .iter()
            .map(|s| s.score)
            .collect()
    };
    let dot = by(Dot);
    assert!(dot[0] > dot[1] && dot[1] > dot[2]);
    let negl2 = by(NegL2Sq);
    assert_eq!(negl2[0], 0.0);
    assert!(negl2[0] > negl2[1] && negl2[1] > negl2[2]);
}
