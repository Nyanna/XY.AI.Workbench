use crate::a::chunking_config::ChunkingConfig;
use crate::a::resident_error::ResidentError;
use crate::b::chunker::Chunker;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use tokenizers::Tokenizer;
use crate::a::resident_error::ResidentError::Model;
use crate::a::resident_error::ResidentError::Config;
pub(crate) fn chunk_tokenizer(
    mut loaded: LoadedTokenizer,
) -> Result<Tokenizer, ResidentError> {
    loaded
        .tokenizer
        .with_truncation(None)
        .map_err(|error| { Model(format!("{}: {error}", loaded.id)) })?;
    Ok(loaded.tokenizer)
}
pub(crate) fn passage_chunker<'a>(
    tokenizer: &'a Tokenizer,
    mut config: ChunkingConfig,
    descriptor: &'a ModelDescriptor,
) -> Result<Chunker<'a>, ResidentError> {
    config.max_tokens = config.max_tokens.min(descriptor.max_seq_len);
    Chunker::with_prefix(tokenizer, config, &descriptor.passage_prefix).map_err(Config)
}
