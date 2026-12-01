use crate::e::load_header::a::impl_index_header_from_kv::a::kv_reader::KvReader;
use crate::a::mismatch::Mismatch;
use std::ops::FnOnce;
use std::option::Option;

impl<'a> KvReader<'a> {
    pub(crate) fn choice<T>(
        &mut self,
        key: &str,
        expected: &str,
        parse: impl FnOnce(&str) -> Option<T>,
    ) -> Option<T> {
        let raw = self.raw(key, expected)?;
        let parsed = parse(raw);
        if parsed.is_none() {
            self.mismatches.push(Mismatch::new(key, expected, raw));
        }
        parsed
    }
}
