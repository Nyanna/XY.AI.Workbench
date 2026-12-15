use crate::a::level_level::LevelLevel;
use crate::b::ptr_cell::PtrCell;
use std::convert::From;
use std::ops::Deref;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

impl PtrCell {
    /// Host-only heap cell with the given initial value.
    pub(crate) fn new_local(level: LevelLevel, initial: u64) -> PtrCell {
        let cell = Arc::new(AtomicU64::new(initial));
        let ptr = NonNull::from(&*cell);
        PtrCell {
            ptr,
            _keepalive: cell,
            level,
        }
    }
}
