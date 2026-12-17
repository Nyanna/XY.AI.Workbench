use crate::a::chunk_chunk::ChunkChunk;
use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::a::impl_chunker_with_prefix::tests::tokenizer::tokenizer;
use std::ops::Index;

#[test]
fn long_multibyte_line_is_covered_and_fits_with_prefix_and_special_tokens() {
    let (tokenizer, prefix) = tokenizer();
    let text = format!("{}終", "日本語 😀 grün A\u{308} ".repeat(90));
    for overlap_tokens in [0, 7] {
        let cfg = ChunkingConfig { max_tokens: 25, overlap_tokens };
        let chunks = Chunker::with_prefix(&tokenizer, cfg, &prefix).unwrap().split(&text).unwrap();
        assert!(chunks.len() > 2);
        assert_eq!(chunks.first().unwrap().byte_range.start, 0);
        assert_eq!(chunks.last().unwrap().byte_range.end, text.len());
        for pair in chunks.windows(2) {
            assert_eq!(pair[0].byte_range.end > pair[1].byte_range.start, overlap_tokens > 0);
            assert!(pair[0].byte_range.end >= pair[1].byte_range.start);
            assert!(pair[0].byte_range.end < pair[1].byte_range.end);
        }
        for chunk in chunks {
            assert_eq!(chunk.line_range, 1..2);
            let slice = &text[chunk.byte_range];
            let encoded = tokenizer.encode(format!("{prefix}{slice}"), true).unwrap();
            assert!(encoded.len() <= cfg.max_tokens);
        }
    }
}
