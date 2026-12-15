use crate::f::collector_load::CollectorLoad;
use crate::e::load_request::LoadRequest;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::vec::Vec;
use std::mem::take;

impl<I> CollectorLoad<I> {
    /// Atomically takes all requests in insertion order.
    pub(crate) fn drain(&self) -> Vec<LoadRequest<I>> {
        take(&mut *lock(&self.requests))
    }
}
