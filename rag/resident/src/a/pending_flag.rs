use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Shared switch; clones share the state.
#[derive(Debug, Clone, Default)]
pub(crate) struct PendingFlag(pub(crate) Arc<AtomicBool>);
