use crate::b::inner_completion::InnerCompletion;
use crate::c::shared_completion::SharedCompletion;
use crate::a::slot_completion::SlotCompletion;
use crate::d::subscription::Subscription;
use std::mem::drop;
use std::ops::Drop;

impl Drop for Subscription {
    fn drop(&mut self) {
        let removed = self.shared.lock().slots.remove(&self.id);
        drop(removed);
    }
}
