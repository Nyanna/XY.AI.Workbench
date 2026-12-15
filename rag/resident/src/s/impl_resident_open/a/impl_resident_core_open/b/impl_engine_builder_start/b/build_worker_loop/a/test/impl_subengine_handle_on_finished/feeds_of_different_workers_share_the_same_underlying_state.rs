use crate::a::device_kind::DeviceKind;
use crate::h::feed_step::FeedStep;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::g::iteration_outcome::IterationOutcome;
use crate::j::subengine_handle::SubengineHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine::fixtureSubengine;
use std::ops::IndexMut;
use std::sync::atomic::Ordering;
use std::time::Instant;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn feeds_of_different_workers_share_the_same_underlying_state() {
    let fx = fixtureSubengine(CpuKind, 1);
    let mut a = fx.handle.feeds_for_worker();
    let mut b = fx.handle.feeds_for_worker();
    let now = Instant::now();
    assert_eq!(a[0].feed(now).claimed, 1);
    assert_eq!(b[0].feed(now).claimed, 2);
    assert_eq!(a[0].feed(now).claimed, 3);
    assert_eq!(fx.pulls.load(Ordering::SeqCst), 3);
}
