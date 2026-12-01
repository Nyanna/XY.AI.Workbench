use crate::d::completion_notifier::CompletionNotifier;
use crate::d::subscription::Subscription;
use std::ops::FnMut;
use std::option::Option::Some;
use std::option::Option;

impl CompletionNotifier {
    /// Subscribes before each `check` call, so no terminal notification is lost.
    pub(crate) async fn wait_for_terminal<S, F>(&self, mut check: F) -> S
    where
        F: FnMut() -> Option<S>,
    {
        loop {
            let sub = self.subscribe();
            if let Some(state) = check() {
                return state;
            }
            sub.await;
        }
    }
}

#[cfg(test)]
#[path = "test/impl_completion_notifier_wait_for_terminal.rs"]
mod tests;
