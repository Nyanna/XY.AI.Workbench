use crate::f::collector_load::CollectorLoad;
use crate::e::load_request::LoadRequest;
use crate::a::lock::lock;

impl<I> CollectorLoad<I> {
    /// Number of collected requests, duplicates included.
    pub(crate) fn len(&self) -> usize {
        lock(&self.requests).len()
    }
}

#[cfg(test)]
#[path = "test/impl_collector_load_len.rs"]
mod tests;
