use crate::a::hash_algorithm_enum::HashAlgorithm;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::a::hash_algorithm_enum::HashAlgorithm::Cryptographic;
use crate::a::hash_algorithm_enum::HashAlgorithm::Fast128;
use crate::a::hash_algorithm_enum::HashAlgorithm::Fast64;

impl HashAlgorithm {
    pub(crate) fn from_text(s: &str) -> Option<HashAlgorithm> {
        match s {
            "fast_64_bit" => Some(Fast64),
            "fast_128_bit" => Some(Fast128),
            "cryptographic" => Some(Cryptographic),
            _ => None,
        }
    }
}
