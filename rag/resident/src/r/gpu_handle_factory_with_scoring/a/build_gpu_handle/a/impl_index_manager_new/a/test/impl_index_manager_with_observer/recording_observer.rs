use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct RecordingObserver(pub(crate) Arc<Mutex<Vec<String>>>);
