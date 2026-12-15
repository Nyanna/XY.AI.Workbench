use tokenizers::Tokenizer;

pub(crate) fn tokenizerIndex(extra: &str) -> Tokenizer {
    let json = format!(
        concat!("{{\"version\":\"1.0\",\"truncation\":null,\"padding\":null,\"added_tokens\":[],",
        "\"normalizer\":null,\"pre_tokenizer\":{{\"type\":\"Whitespace\"}},\"post_processor\":null,",
        "\"decoder\":null,\"model\":{{\"type\":\"WordLevel\",",
        "\"vocab\":{{\"[PAD]\":0,\"[UNK]\":1,\"hello\":2{}}},\"unk_token\":\"[UNK]\"}}}}"),
        extra
    );
    Tokenizer::from_bytes(json.as_bytes()).unwrap()
}
