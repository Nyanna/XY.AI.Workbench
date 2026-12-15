use crate::b::format_error::FormatError;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::fnv1a64_fn::fnv1a64;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::b::format_error::FormatError::TokenizerDefinition;

impl TokenizerFingerprint {
    pub(crate) fn from_loaded(
        loaded: &LoadedTokenizer,
    ) -> Result<TokenizerFingerprint, FormatError> {
        let definition = loaded
            .tokenizer()
            .to_string(false)
            .map_err(|e| TokenizerDefinition(e.to_string()))?;
        Ok(
            TokenizerFingerprint::new(
                TOKENIZER_FP_ALGORITHM,
                fnv1a64(definition.as_bytes()),
            ),
        )
    }
}

#[cfg(test)]
#[path = "test/impl_tokenizer_fingerprint_from_loaded.rs"]
mod tests;
