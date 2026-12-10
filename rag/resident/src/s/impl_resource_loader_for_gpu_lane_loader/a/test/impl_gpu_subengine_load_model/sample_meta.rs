use crate::a::chunk_meta::ChunkMeta;
use std::convert::Into;
use std::option::Option::None;

pub(crate) fn sample_meta() -> ChunkMeta {
    ChunkMeta {
        path: "src/über/main.rs".into(),
        root: "/home/user/project".into(),
        byte_start: 128,
        byte_end: 2048,
        line_start: 7,
        line_end: 63,
        chunk: 2,
        file_len: 4096,
        mtime_secs: -1_700_000_000,
        mtime_nanos: None,
    }
}
