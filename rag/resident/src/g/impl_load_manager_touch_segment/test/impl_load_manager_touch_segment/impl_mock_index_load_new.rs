use crate::e::load_manager::LoadManager;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use std::sync::OnceLock;
use std::sync::atomic::AtomicUsize;

impl MockIndexLoad {
    pub(crate) fn new(mode: Mode) -> Self {
        Self {
            mode,
            calls: AtomicUsize::new(0),
            manager: OnceLock::new(),
        }
    }
}
