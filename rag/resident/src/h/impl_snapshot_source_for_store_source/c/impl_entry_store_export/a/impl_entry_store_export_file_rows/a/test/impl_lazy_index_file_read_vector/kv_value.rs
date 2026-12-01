use crate::b::index_header::IndexHeader;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;

pub(crate) fn kv_value(h: &IndexHeader, key: &str) -> String {
    h.to_kv().into_iter().find(|(k, _)| k == key).unwrap().1
}
