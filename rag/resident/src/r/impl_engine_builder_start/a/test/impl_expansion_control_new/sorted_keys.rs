use crate::f::idle_notice::IdleNotice;
use std::cmp::Ord;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

pub(crate) fn sorted_keys(mut notices: Vec<IdleNotice>) -> Vec<String> {
    notices.sort_by(|a, b| a.key.cmp(&b.key));
    notices.into_iter().map(|n| n.key).collect()
}
