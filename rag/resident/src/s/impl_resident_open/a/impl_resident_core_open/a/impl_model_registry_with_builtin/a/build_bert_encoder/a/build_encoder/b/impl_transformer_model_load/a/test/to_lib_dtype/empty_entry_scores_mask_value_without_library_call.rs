#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_ops::CpuOps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use crate::a::hit_topk::HitTopk;
use crate::a::mask_value::MASK_VALUE;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::d::segment_desc::SegmentDesc;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max_fn::fixtureMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::queries::queries;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::tiled::tiled;
use std::default::Default;
use std::ops::Index;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn empty_entry_scores_mask_value_without_library_call() {
    let f = fixtureMax(&[0, 2]);
    let (q0, _, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0];
    let ops = Arc::new(CpuOps::default());
    let op = tiled(&ops, 4);
    let r = f.req(f.variable(), 0..1, &qs, 3);
    let got = op.top_k(&r).unwrap();
    assert_eq!(got[0].len(), 1);
    assert_eq!(got[0] [0].score, MASK_VALUE * 2.0);
    assert_eq!(ops.matmuls.load(Ordering::SeqCst), 0);
}
