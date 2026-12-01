use crate::l::late_sink::LateSink;
use std::default::Default;

impl<D, E> Default for LateSink<D, E> {
    fn default() -> Self {
        Self::new()
    }
}
