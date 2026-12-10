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
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max_fn::fixtureMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fused::fused;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::queries::queries;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn fused_failures_release_regions() {
    let f = fixtureMax(&[3, 3]);
    let (q0, _, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0];
    for outcome in [
        Ok(LaunchOutcome::Partial {
            queries_done: 0,
            hits: 0,
        }),
        Err("kernel failed".to_string()),
    ] {
        let io = MockIo::new(vec![0.0; 2]);
        let (op, _) = fused(outcome, &io, None);
        let r = op.top_k(&f.req(f.fixed(48), 0..2, &qs, 2));
        assert!(matches!(r, Err(MaxSimError::Launch(_))));
        assert_eq!(io.released.lock().unwrap().len(), 2);
    }
    let io = Arc::new(MockIo {
        fail_alloc: true,
        ..Arc::try_unwrap(MockIo::new(vec![])).ok().unwrap()
    });
    let (op, specs) = fused(Ok(LaunchOutcome::Hits { hits: 0 }), &io, None);
    assert!(
        matches!(op.top_k(& f.req(f.fixed(48), 0..2, & qs, 2)),
        Err(MaxSimError::Launch(_)))
    );
    assert_eq!(io.released.lock().unwrap().len(), 1);
    assert!(specs.lock().unwrap().is_empty());
    let io = Arc::new(MockIo {
        fail_upload: true,
        ..Arc::try_unwrap(MockIo::new(vec![])).ok().unwrap()
    });
    let (op, _) = fused(Ok(LaunchOutcome::Hits { hits: 0 }), &io, None);
    assert!(
        matches!(op.top_k(& f.req(f.fixed(48), 0..2, & qs, 2)),
        Err(MaxSimError::Launch(_)))
    );
}
