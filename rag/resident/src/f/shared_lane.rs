use crate::e::lane::Lane;
use std::sync::Arc;
use std::sync::Mutex;

/// An exclusively usable lane. GPU lanes always have a stream.
pub(crate) type SharedLane = Arc<Mutex<Lane>>;
