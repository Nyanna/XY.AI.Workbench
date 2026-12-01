use crate::i::manifest::Manifest;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

/// Mapping state: current manifest plus the one before it.
#[derive(Clone)]
pub(crate) struct MappingSnapshot {
    pub(crate) current: Arc<Manifest>,
    pub(crate) previous: Option<Arc<Manifest>>,
}
