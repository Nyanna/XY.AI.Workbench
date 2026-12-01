use crate::a::file_meta::FileMeta;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::at_::at;
use std::option::Option;

pub(crate) fn metaChange(size: u64, mtime: u64, ctime: Option<u64>) -> FileMeta {
    FileMeta {
        size,
        mtime: at(mtime),
        ctime: ctime.map(at),
    }
}
