use crate::e::load_header::a::impl_index_header_from_kv::a::kv_reader::KvReader;
use std::borrow::ToOwned;
use std::option::Option;
use std::string::String;

impl<'a> KvReader<'a> {
    pub(crate) fn text(&mut self, key: &str) -> Option<String> {
        self.raw(key, EXPECTED_STRING).map(str::to_owned)
    }
}

pub(crate) const EXPECTED_STRING: &str = "string";
