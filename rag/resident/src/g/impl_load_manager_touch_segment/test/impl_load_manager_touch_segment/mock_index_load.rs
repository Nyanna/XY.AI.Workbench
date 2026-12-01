use crate::e::load_manager::LoadManager;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use std::sync::OnceLock;
use std::sync::Weak;
use std::sync::atomic::AtomicUsize;

pub(crate) struct MockIndexLoad {
    pub(crate) mode: Mode,
    pub(crate) calls: AtomicUsize,
    pub(crate) manager: OnceLock<Weak<LoadManager>>,
}
