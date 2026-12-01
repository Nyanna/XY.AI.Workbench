use crate::a::attempt_manager::AttemptManager;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

impl AttemptManager {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(AttemptManager {
            result: Mutex::new(None),
            done: Condvar::new(),
        })
    }
}
