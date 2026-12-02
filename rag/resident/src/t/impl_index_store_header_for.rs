use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::b::index_header::IndexHeader;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::t::index_preprocessing_id::INDEX_PREPROCESSING_ID;
use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use std::result::Result;

impl IndexStore {
    /// Header binding an index to the model, its tokenizer and the chunk meta layout.
    pub(crate) fn header_for(descriptor: &ModelDescriptor) -> Result<IndexHeader, ResidentError> {
        let tokenizer = LoadedTokenizer::from_descriptor(descriptor)
            .map_err(|e| ResidentError::Model(format!("cannot load tokenizer: {e}")))?;
        let fingerprint = TokenizerFingerprint::from_loaded(&tokenizer)
            .map_err(|e| ResidentError::Model(format!("cannot fingerprint tokenizer: {e}")))?;
        IndexHeader::from_descriptor(descriptor, "", fingerprint, INDEX_PREPROCESSING_ID)
            .map_err(|e| ResidentError::Index(format!("model cannot back an index: {e}")))
    }
}
