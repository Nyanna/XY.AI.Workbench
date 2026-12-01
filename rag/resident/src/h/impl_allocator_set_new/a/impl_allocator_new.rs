use crate::f::allocator::Allocator;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::device_kind::DeviceKind;
use crate::e::pending::Pending;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl Allocator {
    pub(crate) fn new(
        arena: Arena,
        device: DeviceKind,
        bookkeeping: Arc<Bookkeeping>,
    ) -> Allocator {
        Allocator {
            arena: arena.kind,
            capacity: arena.capacity,
            device,
            bookkeeping,
            pending: Mutex::new(Vec::new()),
        }
    }
}
