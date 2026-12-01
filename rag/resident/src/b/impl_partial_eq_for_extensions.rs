use crate::a::extensions::Extensions;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::sync::Arc;

/// Equal when both hold the same types and each type refers to the same shared value.
impl PartialEq for Extensions {
    fn eq(&self, other: &Self) -> bool {
        self.map.len() == other.map.len()
            && self
                .map
                .iter()
                .all(|(key, entry)| {
                    other.map.get(key).is_some_and(|rhs| Arc::ptr_eq(entry, rhs))
                })
    }
}
