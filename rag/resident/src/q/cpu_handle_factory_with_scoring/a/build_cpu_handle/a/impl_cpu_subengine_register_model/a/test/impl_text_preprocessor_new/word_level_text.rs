use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::vocab_text::VOCABText;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;
use tokenizers::Tokenizer;

pub(crate) fn word_levelText() -> Tokenizer {
    let entries: Vec<String> = VOCABText
        .iter()
        .map(|(t, i)| format!("\"{t}\":{i}"))
        .collect();
    let json = format!(
        concat!("{{\"version\":\"1.0\",\"truncation\":null,\"padding\":null,\"added_tokens\":[],",
        "\"normalizer\":null,\"pre_tokenizer\":{{\"type\":\"Whitespace\"}},\"post_processor\":null,",
        "\"decoder\":null,\"model\":{{\"type\":\"WordLevel\",\"vocab\":{{{}}},\"unk_token\":\"[UNK]\"}}}}"),
        entries.join(",")
    );
    Tokenizer::from_bytes(json.as_bytes()).unwrap()
}
