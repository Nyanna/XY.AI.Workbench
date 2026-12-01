use std::option::Option;
use std::string::String;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct ProbeBackend {
    pub(crate) threads: Mutex<Vec<Option<String>>>,
    pub(crate) gate: Option<Arc<(Mutex<bool>, Condvar)>>,
    pub(crate) panic: bool,
}
