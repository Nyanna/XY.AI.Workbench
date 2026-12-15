use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::tokenizer_source::TokenizerSource;
use crate::a::path_id::path_id;
use crate::b::read_tokenizer::read_tokenizer;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result;
use crate::a::tokenizer_load_error::TokenizerLoadError::Normalization;
use crate::a::tokenizer_source::TokenizerSource::File;
use crate::a::tokenizer_source::TokenizerSource::Loaded;

impl TokenizerLoader {
    pub(crate) fn build(&self) -> Result<LoadedTokenizer, TokenizerLoadError> {
        let (tokenizer, id) = match &self.source {
            File(path) => (read_tokenizer(path)?, path_id(path)),
            Loaded { tokenizer, id } => (tokenizer.clone(), id.clone()),
        };
        let normalization = match &self.normalization {
            Some(source) => {
                Some(
                    source
                        .load()
                        .map_err(|cause| Normalization {
                            id: id.clone(),
                            cause,
                        })?,
                )
            }
            None => None,
        };
        LoadedTokenizer::assemble(
            tokenizer,
            id,
            self.schema.clone(),
            self.max_seq_len,
            normalization,
        )
    }
}
