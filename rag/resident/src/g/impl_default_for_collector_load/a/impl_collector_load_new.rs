use crate::f::collector_load::CollectorLoad;
use crate::e::load_request::LoadRequest;
use std::sync::Mutex;
use std::vec::Vec;

impl<I> CollectorLoad<I> {
    pub(crate) fn new() -> Self {
        Self {
            requests: Mutex::new(Vec::new()),
        }
    }
}
