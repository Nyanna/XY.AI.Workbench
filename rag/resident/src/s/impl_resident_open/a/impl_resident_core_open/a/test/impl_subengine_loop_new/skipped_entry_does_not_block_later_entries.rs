use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::g::iteration_outcome::IterationOutcome;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::g::subengine_loop::SubengineLoop;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use crate::c::ticket::Ticket;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::allow_flag::allow_flag;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::meta_subengine_fn::metaSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::warm_fn::warm;
use std::clone::Clone;
use std::time::Instant;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn skipped_entry_does_not_block_later_entries() {
    let f = buildSubengine(100, false, false, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    let mut blocked = metaSubengine(Encoder);
    blocked.allowed = false;
    let skipped = f.own.push(blocked, 1);
    f.own.push(metaSubengine(Encoder), 2);
    f.own.push(metaSubengine(Scorer), 3);
    assert_eq!(f.engine.run_iteration(now).claimed, 1);
    assert_eq!(f.engine.run_iteration(now).claimed, 1);
    assert_eq!(f.engine.run_iteration(now).claimed, 0);
    assert_eq!(skipped.state(), StateQueue::Pending);
    let mut log = f.log.lock().clone();
    log.sort();
    assert_eq!(log, vec![2, 3]);
}
