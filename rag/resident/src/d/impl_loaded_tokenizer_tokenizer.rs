use crate::c::loaded_tokenizer::LoadedTokenizer;
use tokenizers::Tokenizer;
impl LoadedTokenizer {
    pub(crate) fn tokenizer(&self) -> &Tokenizer {
        &self.tokenizer
    }
    pub(crate) fn chunking_tokenizer(&self) -> Result<&Tokenizer, &str> {
        self.chunking_tokenizer
            .get_or_init(|| {
                let mut tokenizer = self.tokenizer.clone();
                tokenizer.with_truncation(None).map_err(|error| error.to_string())?;
                Ok(tokenizer)
            })
            .as_ref()
            .map_err(|error| error.as_str())
    }
}
