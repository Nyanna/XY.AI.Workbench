#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::counting_feed::CountingFeed;
use crate::a::device_kind::DeviceKind;
use crate::i::feed_factory::FeedFactory;
use crate::h::feed_step::FeedStep;
use crate::f::finished_lane::FinishedLane;
use crate::g::finished_router::FinishedRouter;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::fixture_subengine_test::FixtureSubengineTest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::stub_subengine::StubSubengine;
use crate::j::subengine_handle::SubengineHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::stub::stub;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;

pub(crate) fn fixtureSubengine(device: DeviceKind, owned_tag: u64) -> FixtureSubengineTest {
    let builds = Arc::new(AtomicUsize::new(0));
    let pulls = Arc::new(AtomicUsize::new(0));
    let handled = Arc::new(std::sync::Mutex::new(Vec::new()));
    let (b, p, h) = (builds.clone(), pulls.clone(), handled.clone());
    let feeds: FeedFactory = Arc::new(move || {
        b.fetch_add(1, Ordering::SeqCst);
        vec![Box::new(CountingFeed { pulls : p.clone() }) as Box < dyn FeedStep >]
    });
    let router: FinishedRouter = Arc::new(move |lane: FinishedLane| {
        if lane.tag == owned_tag {
            h.lock().unwrap().push(lane.tag);
            Ok(())
        } else {
            Err(lane)
        }
    });
    FixtureSubengineTest {
        handle: SubengineHandle::new(stub("stub"), device, feeds, router),
        builds,
        pulls,
        handled,
    }
}
