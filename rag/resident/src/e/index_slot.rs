use crate::d::index::Index;
use std::sync::Arc;
use std::sync::OnceLock;

/// Lazily activated index: the slot is filled once by the owner at a later point.
pub(crate) type IndexSlot = Arc<OnceLock<Arc<dyn Index>>>;
