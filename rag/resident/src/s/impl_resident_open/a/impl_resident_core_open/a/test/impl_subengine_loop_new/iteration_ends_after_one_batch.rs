use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::g::subengine_loop::SubengineLoop;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use crate::c::ticket::Ticket;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::allow_flag::allow_flag;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::meta_subengine_fn::metaSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::warm_fn::warm;
use std::ops::Deref;
use std::time::Instant;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn iteration_ends_after_one_batch() {
    let f = buildSubengine(100, false, false, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    f.own.push(metaSubengine(Encoder), 1);
    f.own.push(metaSubengine(Scorer), 2);
    f.shared.push(metaSubengine(Encoder), 3);
    let out = f.engine.run_iteration(now);
    assert_eq!(out.claimed, 1);
    assert!(out.idle.is_empty());
    assert_eq!(* f.log.lock(), vec![1]);
    assert!(! f.own.is_empty());
    assert!(! f.shared.is_empty());
}
