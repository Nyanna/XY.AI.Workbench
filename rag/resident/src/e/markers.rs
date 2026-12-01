use crate::d::event::Event;
use std::vec::Vec;

pub(crate) struct Markers {
    pub(crate) events: Vec<Event>,
    pub(crate) prune_at: usize,
}
