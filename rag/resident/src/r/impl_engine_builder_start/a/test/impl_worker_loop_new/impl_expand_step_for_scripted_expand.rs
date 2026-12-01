use crate::a::expand_step::ExpandStep;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_worker_loop_new::tests::scripted_expand::ScriptedExpand;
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
