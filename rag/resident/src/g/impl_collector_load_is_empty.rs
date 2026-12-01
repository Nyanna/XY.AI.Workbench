use crate::f::collector_load::CollectorLoad;
use crate::e::load_request::LoadRequest;
use crate::a::lock::lock;

impl<I> CollectorLoad<I> {
    pub(crate) fn is_empty(&self) -> bool {
        lock(&self.requests).is_empty()
    }
}
