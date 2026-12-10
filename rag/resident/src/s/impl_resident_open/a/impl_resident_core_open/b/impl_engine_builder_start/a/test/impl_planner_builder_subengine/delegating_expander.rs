use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct DelegatingExpander {
    pub(crate) seen_models: Mutex<Vec<String>>,
}
