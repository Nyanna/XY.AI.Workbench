use crate::b::repr::Repr;
use std::clone::Clone;

/// Immutable compact set of `u64` IDs.
#[derive(Clone, Debug)]
pub(crate) struct EntrySet {
    pub(crate) repr: Repr,
    pub(crate) len: u128,
}
