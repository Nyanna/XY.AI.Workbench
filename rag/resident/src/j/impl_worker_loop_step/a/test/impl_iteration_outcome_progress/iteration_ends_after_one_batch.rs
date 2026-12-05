use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::allow_flag::allow_flag;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::build_subengine::buildSubengine;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::meta_subengine_fn::metaSubengine;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::warm_fn::warm;
use std::time::Instant;

#[test]
fn iteration_ends_after_one_batch() {
    let f = buildSubengine(100, false, false, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    f.own.push(metaSubengine(ResourceKind::Encoder), 1);
    f.own.push(metaSubengine(ResourceKind::Scorer), 2);
    f.shared.push(metaSubengine(ResourceKind::Encoder), 3);
    let out = f.engine.run_iteration(now);
    assert_eq!(out.claimed, 1);
    assert!(out.idle.is_empty());
    assert_eq!(* f.log.lock(), vec![1]);
    assert!(! f.own.is_empty());
    assert!(! f.shared.is_empty());
}
