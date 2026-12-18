//! Concrete layer implementations (grep, BM25, AST, cache, ...).
pub mod dir_cache;
pub mod glob_layer;
pub mod grep_layer;
pub mod merge_layer;
pub mod trigram;
pub(crate) mod corpus_files;
pub mod resident;
