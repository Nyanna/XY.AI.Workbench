use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::resource_loader::ResourceLoader;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::c::tokenizer_loader::TokenizerLoader;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl ResourceLoader<LoadedTokenizer> for TokenizerLoader {
    fn load(&self) -> Result<LoadedTokenizer, String> {
        self.build().map_err(|e| e.to_string())
    }
}
