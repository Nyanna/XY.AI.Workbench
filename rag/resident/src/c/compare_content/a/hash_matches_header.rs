use crate::b::hash_algorithm::HASH_ALGORITHM;
use crate::a::hash_version::HASH_VERSION;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use std::cmp::PartialEq;

/// True when the header's hash algorithm and version match this module's hash.
pub(crate) fn hash_matches_header(header: &IndexHeader) -> bool {
    header.hash_algorithm == HASH_ALGORITHM && header.hash_version == HASH_VERSION
}
