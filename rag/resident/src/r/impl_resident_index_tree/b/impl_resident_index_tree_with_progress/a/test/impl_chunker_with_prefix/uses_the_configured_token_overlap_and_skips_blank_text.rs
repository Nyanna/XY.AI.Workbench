use crate::a::chunk_chunk::ChunkChunk;
use crate::a::chunking_config::ChunkingConfig;
use crate::d::chunk_text::chunk_text;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::a::impl_chunker_with_prefix::tests::tokenizer::tokenizer;
use std::default::Default;
use std::ops::Index;

#[test]
fn uses_the_configured_token_overlap_and_skips_blank_text() {
    let (tokenizer, _) = tokenizer();
    let cfg = ChunkingConfig { max_tokens: 12, overlap_tokens: 3 };
    let text = "word ".repeat(50);
    let chunks = chunk_text(&text, &tokenizer, &cfg, 2);
    assert!(chunks.len() > 1);
    for pair in chunks.windows(2) {
        let overlap = &text[pair[1].byte_range.start..pair[0].byte_range.end];
        assert_eq!(tokenizer.encode(overlap, false).unwrap().len(), cfg.overlap_tokens);
    }
    assert!(chunk_text(" \n\t ", &tokenizer, &cfg, 2).is_empty());
    assert_eq!(ChunkingConfig::default(), ChunkingConfig { max_tokens: 256, overlap_tokens: 32 });
}
