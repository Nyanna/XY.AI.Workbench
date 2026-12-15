use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::g::index_store::IndexStore;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use std::result::Result;
use crate::a::resident_error::ResidentError::Index;
use crate::a::resident_error::ResidentError::Model;

impl IndexStore {
    /// Header binding an index to the model, its tokenizer and the chunk meta layout.
    pub(crate) fn header_for(descriptor: &ModelDescriptor) -> Result<IndexHeader, ResidentError> {
        let tokenizer = LoadedTokenizer::from_descriptor(descriptor)
            .map_err(|e| Model(format!("cannot load tokenizer: {e}")))?;
        let fingerprint = TokenizerFingerprint::from_loaded(&tokenizer)
            .map_err(|e| Model(format!("cannot fingerprint tokenizer: {e}")))?;
        IndexHeader::from_descriptor(descriptor, "", fingerprint, INDEX_PREPROCESSING_ID)
            .map_err(|e| Index(format!("model cannot back an index: {e}")))
    }
}

/// Identifies the meta layout of resident index entries in the index header.
pub(crate) const INDEX_PREPROCESSING_ID: &str = "resident.chunk_meta.v1";
