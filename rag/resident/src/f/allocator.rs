use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::device_kind::DeviceKind;
use crate::e::pending::Pending;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

/// Thread-safe; `Send + Sync`.
pub(crate) struct Allocator {
    pub(crate) arena: ArenaKind,
    pub(crate) capacity: u64,
    pub(crate) device: DeviceKind,
    pub(crate) bookkeeping: Arc<Bookkeeping>,
    pub(crate) pending: Mutex<Vec<Pending>>,
}
