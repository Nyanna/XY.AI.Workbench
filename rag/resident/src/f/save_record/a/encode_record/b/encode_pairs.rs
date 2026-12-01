use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::f::save_record::a::encode_record::a::escape::escape;
use std::collections::BTreeMap;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

pub(crate) fn encode_pairs(map: &BTreeMap<AxisCapability, ValueCapability>) -> String {
    map.iter()
        .map(|(a, v)| format!("{}={}", escape(a.as_str()), escape(v.as_str())))
        .collect::<Vec<_>>()
        .join(";")
}
