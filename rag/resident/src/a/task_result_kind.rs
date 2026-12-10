use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// How the final step output of a task is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TaskResultKind {
    Embeddings { dim: usize },
    EntryRefs,
    Hits,
}
