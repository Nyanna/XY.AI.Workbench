use crate::b::index_header::IndexHeader;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn with_kv(h: &IndexHeader, key: &str, value: &str) -> Vec<(String, String)> {
    h.to_kv()
        .into_iter()
        .map(|(k, v)| if k == key { (k, value.to_string()) } else { (k, v) })
        .collect()
}
