use crate::a::file_meta::FileMeta;
use crate::b::file_record::FileRecord;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::at_::at;
use std::option::Option::None;

pub(crate) fn recordChange(m: FileMeta) -> FileRecord {
    FileRecord {
        meta: m,
        reference: at(10_000),
        stamp: None,
        content_hash: None,
    }
}
