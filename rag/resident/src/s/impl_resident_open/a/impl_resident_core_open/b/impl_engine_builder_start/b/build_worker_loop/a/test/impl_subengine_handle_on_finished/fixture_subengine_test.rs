use std::sync::Mutex;
use crate::j::subengine_handle::SubengineHandle;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct FixtureSubengineTest {
    pub(crate) handle: SubengineHandle,
    pub(crate) builds: Arc<AtomicUsize>,
    pub(crate) pulls: Arc<AtomicUsize>,
    pub(crate) handled: Arc<Mutex<Vec<u64>>>,
}
