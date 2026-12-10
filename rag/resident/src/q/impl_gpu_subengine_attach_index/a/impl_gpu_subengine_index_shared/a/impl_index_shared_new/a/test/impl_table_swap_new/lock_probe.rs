use crate::h::launcher::Launcher;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

pub(crate) struct LockProbe {
    pub(crate) launcher: Arc<Mutex<Option<Arc<Launcher>>>>,
    pub(crate) observed_warm: AtomicBool,
    pub(crate) reached: AtomicBool,
}
