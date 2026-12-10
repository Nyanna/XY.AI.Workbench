#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_ops::CpuOps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use crate::a::hit_topk::HitTopk;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::d::segment_desc::SegmentDesc;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::assert_hits::assert_hits;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max_fn::fixtureMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::queries::queries;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::tiled::tiled;
use std::default::Default;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn variable_layout_matches_reference_for_all_tile_sizes() {
    let f = fixtureMax(&[3, 0, 5, 2]);
    let (q0, q1, q2) = queries();
    let qs: Vec<&[f32]> = vec![& q0, & q1, & q2];
    for tile in [1, 2, 3, 4, 5, 100] {
        let ops = Arc::new(CpuOps::default());
        let op = tiled(&ops, tile);
        let r = f.req(f.variable(), 0..4, &qs, 10);
        let got = op.top_k(&r).unwrap();
        assert_hits(&got, &f.expected(0..4, &qs, 10));
        assert!(ops.max_elems.load(Ordering::SeqCst) <= 2 * tile);
    }
}
