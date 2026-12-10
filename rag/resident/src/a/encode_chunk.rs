use std::result::Result;
use std::string::String;
use std::string::ToString;
use tokenizers::Encoding;
use tokenizers::Tokenizer;

pub(crate) fn encodeChunk(tokenizer: &Tokenizer, text: &str, special: bool) -> Result<Encoding, String> {
    tokenizer.encode(text, special).map_err(|error| error.to_string())
}
