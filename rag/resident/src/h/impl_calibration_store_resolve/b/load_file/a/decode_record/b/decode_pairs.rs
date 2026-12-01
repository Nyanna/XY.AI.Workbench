use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::a::unescape::unescape;
use std::collections::BTreeMap;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn decode_pairs(s: &str) -> Option<BTreeMap<AxisCapability, ValueCapability>> {
    let mut map = BTreeMap::new();
    if s.is_empty() {
        return Some(map);
    }
    for part in s.split(';') {
        let (a, v) = part.split_once('=')?;
        map.insert(Name::new(unescape(a)), Name::new(unescape(v)));
    }
    Some(map)
}
