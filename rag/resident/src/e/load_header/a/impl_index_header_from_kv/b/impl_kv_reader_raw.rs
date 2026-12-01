use crate::e::load_header::a::impl_index_header_from_kv::a::kv_reader::KvReader;
use crate::a::mismatch::Mismatch;
use std::option::Option;

impl<'a> KvReader<'a> {
    pub(crate) fn raw(&mut self, key: &str, expected: &str) -> Option<&'a str> {
        let found = self.map.get(key).copied();
        if found.is_none() {
            self.mismatches.push(Mismatch::new(key, expected, MISSING));
        }
        found
    }
}

pub(crate) const MISSING: &str = "<fehlt>";
