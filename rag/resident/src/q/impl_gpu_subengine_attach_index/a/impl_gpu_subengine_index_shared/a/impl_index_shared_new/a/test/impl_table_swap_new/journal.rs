use std::default::Default;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct Journal(pub(crate) Mutex<Vec<String>>);
