use crate::b::slot_background::SlotBackground;
use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct FutureShared<T> {
    pub(crate) slot: Mutex<SlotBackground<T>>,
    pub(crate) cv: Condvar,
}
