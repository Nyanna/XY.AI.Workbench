use crate::a::profile_selector::ProfileSelector;
use std::sync::atomic::AtomicBool;

impl ProfileSelector {
    pub(crate) fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_profile_selector_new.rs"]
mod tests;
