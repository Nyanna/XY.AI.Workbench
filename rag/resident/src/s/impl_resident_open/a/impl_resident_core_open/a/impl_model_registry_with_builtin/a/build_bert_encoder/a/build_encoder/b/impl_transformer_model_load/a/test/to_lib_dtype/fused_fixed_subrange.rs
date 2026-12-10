use crate::e::batch_spec::BatchSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::exec::Exec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::a::hit_topk::HitTopk;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use crate::f::top_k_request::TopKRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::assert_hits::assert_hits;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max_fn::fixtureMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::flat::flat;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fused::fused;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::queries::queries;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_max::regionMax;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn fused_fixed_subrange() {
    let f = fixtureMax(&[3, 3, 3, 3]);
    let (q0, q1, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0, & q1];
    let io = MockIo::new(flat(&f.score_matrix(1..4, &qs)));
    let params = Some(regionMax(5, 8));
    let (op, specs) = fused(Ok(LaunchOutcome::Hits { hits: 0 }), &io, params);
    let got = op.top_k(&f.req(f.fixed(48), 1..4, &qs, 2)).unwrap();
    assert_hits(&got, &f.expected(1..4, &qs, 2));
    let specs = specs.lock().unwrap();
    assert_eq!(specs.len(), 1);
    assert_eq!(specs[0].query_count, 2);
    assert_eq!(specs[0].params, params);
    assert_eq!(specs[0].segments[0].base, 48);
    assert_eq!(specs[0].segments[0].entries, 3);
    assert_eq!(* io.alloc_bytes.lock().unwrap(), vec![2 * 3 * 4]);
    assert_eq!(io.released.lock().unwrap().len(), 2);
}
