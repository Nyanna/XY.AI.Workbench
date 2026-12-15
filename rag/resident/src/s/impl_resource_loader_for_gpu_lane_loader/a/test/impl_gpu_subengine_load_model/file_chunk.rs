use crate::a::chunk_meta::ChunkMeta;
use crate::a::file_mtime::file_mtime;
use std::convert::Into;
use std::fs;
use std::option::Option::Some;
use std::path::Path;
use std::fs::metadata;

pub(crate) fn file_chunk(root: &Path, path: &str, start: u64, end: u64) -> ChunkMeta {
    let stat = metadata(root.join(path)).unwrap();
    let (mtime_secs, mtime_nanos) = file_mtime(&stat).unwrap();
    ChunkMeta {
        path: path.into(),
        root: root.to_str().unwrap().into(),
        byte_start: start,
        byte_end: end,
        line_start: 2,
        line_end: 3,
        chunk: 1,
        file_len: stat.len(),
        mtime_secs,
        mtime_nanos: Some(mtime_nanos),
    }
}
