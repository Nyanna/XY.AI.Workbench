use crate::h::feed_step::FeedStep;
use crate::g::iteration_outcome::IterationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::log_worker::LogWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_feed::ScriptedFeed;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::outcome_fn::outcome;
use std::boxed::Box;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl ScriptedFeed {
    pub(crate) fn boxed(
        name: &'static str,
        log: &LogWorker,
        claims: &[usize],
    ) -> (Box<dyn FeedStep>, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let script = claims.iter().rev().map(|&c| outcome(c)).collect();
        let feed = ScriptedFeed {
            name,
            log: Arc::clone(log),
            script,
            calls: Arc::clone(&calls),
            on_call: None,
        };
        (Box::new(feed), calls)
    }
}
