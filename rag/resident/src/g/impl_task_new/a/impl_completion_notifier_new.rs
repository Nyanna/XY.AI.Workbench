use crate::d::completion_notifier::CompletionNotifier;
use std::default::Default;

impl CompletionNotifier {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}
