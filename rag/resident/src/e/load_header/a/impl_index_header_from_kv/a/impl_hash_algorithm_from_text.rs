use crate::a::hash_algorithm_enum::HashAlgorithm;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl HashAlgorithm {
    pub(crate) fn from_text(s: &str) -> Option<HashAlgorithm> {
        match s {
            "fast_64_bit" => Some(HashAlgorithm::Fast64),
            "fast_128_bit" => Some(HashAlgorithm::Fast128),
            "cryptographic" => Some(HashAlgorithm::Cryptographic),
            _ => None,
        }
    }
}
