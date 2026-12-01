use crate::f::collector_load::CollectorLoad;
use std::default::Default;

impl<I> Default for CollectorLoad<I> {
    fn default() -> Self {
        Self::new()
    }
}
