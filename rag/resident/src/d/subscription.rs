use crate::c::shared_completion::SharedCompletion;
use std::sync::Arc;

/// Registered interest; resolves once `notify_all` has occurred since subscription.
#[must_use]
#[derive(Debug)]
pub(crate) struct Subscription {
    pub(crate) shared: Arc<SharedCompletion>,
    pub(crate) id: u64,
}
