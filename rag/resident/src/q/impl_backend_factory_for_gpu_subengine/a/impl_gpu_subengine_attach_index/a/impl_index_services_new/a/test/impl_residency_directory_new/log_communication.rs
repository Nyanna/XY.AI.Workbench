use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) type LogCommunication = Arc<Mutex<Vec<String>>>;
