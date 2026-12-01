use crate::c::shared_completion::SharedCompletion;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

/// Cheap to clone; all clones share the same notifier.
#[derive(Clone, Default, Debug)]
pub(crate) struct CompletionNotifier {
    pub(crate) shared: Arc<SharedCompletion>,
}
