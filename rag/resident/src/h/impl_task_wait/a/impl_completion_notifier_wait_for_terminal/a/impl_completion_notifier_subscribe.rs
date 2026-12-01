use crate::d::completion_notifier::CompletionNotifier;
use crate::b::inner_completion::InnerCompletion;
use crate::c::shared_completion::SharedCompletion;
use crate::a::slot_completion::SlotCompletion;
use crate::d::subscription::Subscription;
use std::clone::Clone;
use std::default::Default;
use std::mem::drop;
use std::sync::Arc;

impl CompletionNotifier {
    /// Registers interest now; any later `notify_all` is observed by the result.
    pub(crate) fn subscribe(&self) -> Subscription {
        let mut inner = self.shared.lock();
        let id = inner.next_id;
        inner.next_id = inner.next_id.wrapping_add(1);
        inner.slots.insert(id, SlotCompletion::default());
        drop(inner);
        Subscription {
            shared: Arc::clone(&self.shared),
            id,
        }
    }
}
