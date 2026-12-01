#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::sep::SEP;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::vocab_encoding::VOCABEncoding;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;
use tokenizers::Tokenizer;

pub(crate) fn tokenizerEncoding(with_specials: bool) -> Tokenizer {
    let mut entries: Vec<String> = VOCABEncoding
        .iter()
        .map(|(t, i)| format!("\"{t}\":{i}"))
        .collect();
    entries.push(format!("\"[SEP]\":{SEP}"));
    let post = if with_specials {
        concat!(
            "{\"type\":\"TemplateProcessing\",",
            "\"single\":[{\"SpecialToken\":{\"id\":\"[CLS]\",\"type_id\":0}},",
            "{\"Sequence\":{\"id\":\"A\",\"type_id\":0}},",
            "{\"SpecialToken\":{\"id\":\"[SEP]\",\"type_id\":0}}],",
            "\"pair\":[{\"Sequence\":{\"id\":\"A\",\"type_id\":0}},",
            "{\"Sequence\":{\"id\":\"B\",\"type_id\":1}}],", "\"special_tokens\":{",
            "\"[CLS]\":{\"id\":\"[CLS]\",\"ids\":[10],\"tokens\":[\"[CLS]\"]},",
            "\"[SEP]\":{\"id\":\"[SEP]\",\"ids\":[11],\"tokens\":[\"[SEP]\"]}}}"
        )
    } else {
        "null"
    };
    let json = format!(
        concat!("{{\"version\":\"1.0\",\"truncation\":null,\"padding\":null,",
        "\"added_tokens\":[{{\"id\":1,\"content\":\"[PAD]\",\"single_word\":false,",
        "\"lstrip\":false,\"rstrip\":false,\"normalized\":false,\"special\":true}}],",
        "\"normalizer\":null,\"pre_tokenizer\":{{\"type\":\"Whitespace\"}},\"post_processor\":{},",
        "\"decoder\":null,\"model\":{{\"type\":\"WordLevel\",\"vocab\":{{{}}},\"unk_token\":\"[UNK]\"}}}}"),
        post, entries.join(",")
    );
    Tokenizer::from_bytes(json.as_bytes()).unwrap()
}
