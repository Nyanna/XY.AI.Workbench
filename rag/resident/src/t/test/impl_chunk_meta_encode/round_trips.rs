use crate::t::chunk_meta::ChunkMeta;
use proptest::prelude::*;

proptest! {
    #[test]
    fn round_trips(
        path in ".{0,40}",
        root in ".{0,40}",
        byte_start in any::<u64>(),
        byte_end in any::<u64>(),
        line_start in any::<u32>(),
        line_end in any::<u32>(),
        chunk in any::<u32>(),
        file_len in any::<u64>(),
        mtime_secs in any::<i64>(),
        mtime_nanos in proptest::option::of(0..1_000_000_000u32),
    ) {
        let meta = ChunkMeta {
            path,
            root,
            byte_start,
            byte_end,
            line_start,
            line_end,
            chunk,
            file_len,
            mtime_secs,
            mtime_nanos,
        };
        assert_eq!(ChunkMeta::decode(&meta.encode()), Ok(meta));
    }
}
