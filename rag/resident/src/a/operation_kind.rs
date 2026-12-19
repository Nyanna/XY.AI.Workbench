use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::marker::Copy;
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum OperationKind {
    Tokenization,
    Chunking,
    Embedding,
    Pooling,
    L2Normalization,
    Similarity,
    TopK,
    IndexWrite,
    Inference,
    DeviceToRam,
}
