use crate::c::pool_shared::PoolShared;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::vec::Vec;

/// Named pool of low-priority worker threads.
pub(crate) struct BackgroundPool {
    pub(crate) name: String,
    pub(crate) threads: usize,
    pub(crate) shared: Arc<PoolShared>,
    pub(crate) workers: Mutex<Vec<JoinHandle<()>>>,
}
