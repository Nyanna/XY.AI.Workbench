use crate::a::chunk_chunk::ChunkChunk;
use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::a::impl_chunker_with_prefix::tests::tokenizer::tokenizer;
use std::iter::Iterator;

#[test]
fn prefers_line_ends_and_reports_one_based_half_open_lines() {
    let (tokenizer, prefix) = tokenizer();
    let line = "grün ist eine Farbe.\n";
    let text = line.repeat(5);
    let max_tokens = tokenizer.encode(format!("{prefix}{line}grün"), true).unwrap().len();
    let cfg = ChunkingConfig { max_tokens, overlap_tokens: 0 };
    let chunks = Chunker::with_prefix(&tokenizer, cfg, &prefix).unwrap().split(&text).unwrap();
    assert_eq!(chunks.len(), 5);
    for (i, chunk) in chunks.iter().enumerate() {
        assert_eq!(chunk.index, i);
        assert_eq!(chunk.byte_range, i * line.len()..(i + 1) * line.len());
        assert_eq!(chunk.line_range, i + 1..i + 2);
    }
}
