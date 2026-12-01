use crate::b::queue_state::QueueState;
use std::sync::Condvar;
use std::sync::Mutex;

pub(crate) struct PoolShared {
    pub(crate) state: Mutex<QueueState>,
    pub(crate) cv: Condvar,
}
