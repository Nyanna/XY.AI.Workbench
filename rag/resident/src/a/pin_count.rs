use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

/// Shared pin counter of one region. Clones share the same counter.
#[derive(Clone, Debug, Default)]
pub(crate) struct PinCount(pub(crate) Arc<AtomicUsize>);
