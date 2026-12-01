use crate::k::planner::Planner;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn engine_index(&self, name: &str) -> Option<usize> {
        self.engines.iter().position(|(n, _)| n == name)
    }
}
