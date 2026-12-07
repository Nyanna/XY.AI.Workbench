use super::{chunk_text, Chunker};
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::t::chunking_config::ChunkingConfig;
use crate::t::resident_descriptor::resident_descriptor;
use std::path::Path;
use tokenizers::Tokenizer;

fn tokenizer() -> (Tokenizer, String) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let descriptor = resident_descriptor(&dir).unwrap();
    let mut tokenizer = Tokenizer::from_file(dir.join(TOKENIZER_FILE_NAME)).unwrap();
    tokenizer.with_padding(None);
    tokenizer.with_truncation(None).unwrap();
    (tokenizer, descriptor.passage_prefix)
}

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
