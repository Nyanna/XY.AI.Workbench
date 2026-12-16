use log::Level;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct CaptureLogger {
    pub(crate) records: Mutex<Vec<(Level, String)>>,
}
