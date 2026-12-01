use crate::a::tokenizer_schema::TokenizerSchema;
use std::string::ToString;

pub(crate) fn schema() -> TokenizerSchema {
    TokenizerSchema {
        query_prefix: "query: ".to_string(),
        passage_prefix: "passage: ".to_string(),
    }
}
