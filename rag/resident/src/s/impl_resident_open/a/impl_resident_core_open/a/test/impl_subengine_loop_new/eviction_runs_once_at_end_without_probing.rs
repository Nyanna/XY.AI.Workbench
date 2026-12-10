#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::enc::ENC;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::score_const::SCORE;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::allow_flag::allow_flag;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::warm_fn::warm;
use std::ops::Add;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;

#[test]
fn eviction_runs_once_at_end_without_probing() {
    let f = buildSubengine(5, false, true, allow_flag());
    let t0 = Instant::now();
    warm(&f, t0);
    let out = f.engine.run_iteration(t0 + Duration::from_secs(1));
    assert!(out.evicted.is_empty());
    let out = f.engine.run_iteration(t0 + Duration::from_secs(1000));
    assert_eq!(out.evicted, vec![ENC.to_string(), SCORE.to_string()]);
    assert!(out.idle.is_empty());
}
