use crate::e::load_request::LoadRequest;
use std::sync::Mutex;
use std::vec::Vec;

/// Thread-safe collector of load requests.
pub(crate) struct CollectorLoad<I> {
    pub(crate) requests: Mutex<Vec<LoadRequest<I>>>,
}
