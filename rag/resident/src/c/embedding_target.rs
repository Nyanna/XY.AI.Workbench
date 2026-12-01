use crate::a::entry_id::EntryId;
use crate::b::entry_metadata::EntryMetadata;
use crate::a::extensions::Extensions;
use crate::a::target_error::TargetError;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::vec::Vec;

pub(crate) trait EmbeddingTarget: Send + Sync {
    fn write(
        &self,
        vectors: Vec<Vec<f32>>,
        metadata: Vec<EntryMetadata>,
        extensions: &Extensions,
    ) -> Result<Vec<EntryId>, TargetError>;
}
