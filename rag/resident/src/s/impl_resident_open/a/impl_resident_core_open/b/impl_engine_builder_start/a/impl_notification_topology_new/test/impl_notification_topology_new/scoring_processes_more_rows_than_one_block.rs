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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lcg_cpu_subengine::LcgCpuSubengine;
use crate::a::metric::Metric;
use crate::l::impl_cpu_context_score::a::score_block_rows::SCORE_BLOCK_ROWS;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::temp_dir_cpu::TempDirCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::assert_close_cpu_subengine::assert_closeCpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::attached_cpu::attachedCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::dot_ref_cpu_subengine::dot_refCpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::f16_round::f16_round;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::request_cpu::requestCpu;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn scoring_processes_more_rows_than_one_block() {
    let mut rng = LcgCpuSubengine(5);
    let total = SCORE_BLOCK_ROWS * 2 + 37;
    let rows: Vec<(u64, Vec<f32>)> = (1..=total as u64)
        .map(|i| (i, rng.vector(DIMCpu)))
        .collect();
    let (_dir, sub, id) = attachedCpu(&rows);
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    let query = rng.vector(DIMCpu);
    let entries: Vec<EntryId> = (1..=total as u64).rev().map(EntryId).collect();
    let result = ctx.score(&requestCpu(&id, Metric::Dot, &query, &entries)).unwrap();
    assert_eq!(result.scored.len(), total);
    for (scored, expected_id) in result.scored.iter().zip((1..=total as u64).rev()) {
        assert_eq!(scored.entry, EntryId(expected_id));
        assert_closeCpuSubengine(
            scored.score,
            dot_refCpuSubengine(&query, &f16_round(&rows[expected_id as usize - 1].1)),
        );
    }
}
