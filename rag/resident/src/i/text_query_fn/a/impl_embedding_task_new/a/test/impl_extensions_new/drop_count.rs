use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct DropCount(pub(crate) Arc<AtomicUsize>);
