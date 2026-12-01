use crate::c::combination::Combination;
use crate::a::name::Name;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

pub(crate) fn describe(c: &Combination) -> String {
    c.iter()
        .map(|(a, v)| format!("{}={}", a.as_str(), v.as_str()))
        .collect::<Vec<_>>()
        .join(",")
}
