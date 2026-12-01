use crate::e::load_header::a::impl_index_header_from_kv::a::expected_u64::EXPECTED_U64;
use crate::e::load_header::a::impl_index_header_from_kv::a::kv_reader::KvReader;
use crate::a::mismatch::Mismatch;
use crate::e::load_header::a::impl_index_header_from_kv::a::parse_u64::parse_u64;
use std::option::Option;

impl<'a> KvReader<'a> {
    pub(crate) fn number(&mut self, key: &str) -> Option<u64> {
        let raw = self.raw(key, EXPECTED_U64)?;
        let parsed = parse_u64(raw);
        if parsed.is_none() {
            self.mismatches.push(Mismatch::new(key, EXPECTED_U64, raw));
        }
        parsed
    }
}
