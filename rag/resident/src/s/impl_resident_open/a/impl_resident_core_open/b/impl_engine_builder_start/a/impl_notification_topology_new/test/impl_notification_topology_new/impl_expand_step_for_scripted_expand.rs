use crate::b::expand_step::ExpandStep;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_expand::ScriptedExpand;
use std::convert::Into;
use std::sync::atomic::Ordering;

impl ExpandStep for ScriptedExpand {
    fn expand_next(&mut self) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.log.lock().unwrap().push("expand".into());
        if self.remaining == 0 {
            return false;
        }
        self.remaining -= 1;
        true
    }
}
