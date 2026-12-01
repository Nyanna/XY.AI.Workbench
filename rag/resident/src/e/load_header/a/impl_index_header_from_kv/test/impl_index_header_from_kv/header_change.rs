use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
#[cfg(test)]
use crate::e::load_header::a::impl_index_header_from_kv::impl_index_header_from_kv::tests::sample_header::sample_header;

pub(crate) fn headerChange(algorithm: HashAlgorithm, version: u64) -> IndexHeader {
    let base = sample_header();
    IndexHeader {
        hash_algorithm: algorithm,
        hash_version: version,
        ..base
    }
}
