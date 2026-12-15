use crate::a::device_kind::DeviceKind;
use crate::h::feed_step::FeedStep;
use crate::f::finished_lane::FinishedLane;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
use crate::g::iteration_outcome::IterationOutcome;
use crate::j::subengine_handle::SubengineHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine::fixtureSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::lane_with_tag::lane_with_tag;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Instant;
use std::vec::Vec;
use crate::a::device_kind::DeviceKind::GpuKind;
use std::thread::spawn;

#[test]
fn usable_concurrently_from_many_threads() {
    let fx = Arc::new(fixtureSubengine(GpuKind, 5));
    let joins: Vec<_> = (0..4)
        .map(|_| {
            let fx = fx.clone();
            spawn(move || {
                let mut feeds = fx.handle.feeds_for_worker();
                feeds[0].feed(Instant::now());
                assert!(fx.handle.on_finished(lane_with_tag(5)).is_ok());
                assert!(fx.handle.on_finished(lane_with_tag(6)).is_err());
            })
        })
        .collect();
    for j in joins {
        j.join().unwrap();
    }
    assert_eq!(fx.builds.load(Ordering::SeqCst), 4);
    assert_eq!(fx.pulls.load(Ordering::SeqCst), 4);
    assert_eq!(fx.handled.lock().unwrap().len(), 4);
}
