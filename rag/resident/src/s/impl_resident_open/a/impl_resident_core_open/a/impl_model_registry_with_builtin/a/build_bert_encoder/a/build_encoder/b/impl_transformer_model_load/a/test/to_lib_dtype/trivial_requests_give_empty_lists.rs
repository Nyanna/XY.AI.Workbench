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
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max_fn::fixtureMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::queries::queries;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::tiled::tiled;
use std::default::Default;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn trivial_requests_give_empty_lists() {
    let f = fixtureMax(&[3, 2]);
    let (q0, q1, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0, & q1];
    let op = tiled(&Arc::new(CpuOps::default()), 2);
    assert_eq!(
        op.top_k(& f.req(f.variable(), 0..2, & qs, 0)).unwrap(), vec![Vec::<HitTopk
        >::new(); 2]
    );
    assert_eq!(
        op.top_k(& f.req(f.variable(), 1..1, & qs, 3)).unwrap(), vec![Vec::<HitTopk
        >::new(); 2]
    );
    let none: Vec<&[f32]> = Vec::new();
    assert!(op.top_k(& f.req(f.variable(), 0..2, & none, 3)).unwrap().is_empty());
}
