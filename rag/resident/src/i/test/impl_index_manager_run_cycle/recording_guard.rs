use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct RecordingGuard(pub(crate) Arc<Mutex<Vec<String>>>, pub(crate) String);
