use crate::h::feed_step::FeedStep;
use crate::g::iteration_outcome::IterationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_feed::ScriptedFeed;
use std::ops::FnMut;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl FeedStep for ScriptedFeed {
    fn feed(&mut self, _now: Instant) -> IterationOutcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.log.lock().unwrap().push(format!("feed:{}", self.name));
        if let Some(f) = self.on_call.as_mut() {
            f();
        }
        self.script.pop().unwrap_or_default()
    }
}
