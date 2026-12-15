use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;
use tokenizers::Tokenizer;

pub(crate) fn word_levelTokenizer(vocab: &[(&str, u32)], normalizer: &str) -> Tokenizer {
    let entries: Vec<String> = vocab
        .iter()
        .map(|(t, i)| format!("\"{t}\":{i}"))
        .collect();
    let json = format!(
        concat!("{{\"version\":\"1.0\",\"truncation\":null,\"padding\":null,\"added_tokens\":[],",
        "\"normalizer\":{},\"pre_tokenizer\":{{\"type\":\"Whitespace\"}},\"post_processor\":null,",
        "\"decoder\":null,\"model\":{{\"type\":\"WordLevel\",\"vocab\":{{{}}},\"unk_token\":\"[UNK]\"}}}}"),
        normalizer, entries.join(",")
    );
    Tokenizer::from_bytes(json.as_bytes()).unwrap()
}
