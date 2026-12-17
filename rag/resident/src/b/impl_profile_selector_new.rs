use crate::a::profile_selector::ProfileSelector;
use std::sync::atomic::AtomicBool;

impl ProfileSelector {
    pub(crate) fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
        }
    }
}
