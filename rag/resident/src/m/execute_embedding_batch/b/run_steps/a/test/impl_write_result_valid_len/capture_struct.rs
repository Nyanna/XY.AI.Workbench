use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct Capture {
    pub(crate) records: Mutex<Vec<String>>,
}
