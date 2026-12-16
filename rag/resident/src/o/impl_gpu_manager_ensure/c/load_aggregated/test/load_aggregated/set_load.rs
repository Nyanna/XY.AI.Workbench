use crate::d::scope::Scope::Set;
use crate::c::entry_set::EntrySet;
use crate::d::scope::Scope;
use std::iter::Iterator;

pub(crate) fn setLoad(ids: &[u64]) -> Scope {
    Set(EntrySet::from_ids(ids.iter().copied()))
}
