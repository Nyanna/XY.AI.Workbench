use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::a::hash_algorithm_enum::HashAlgorithm::Cryptographic;
use crate::a::hash_algorithm_enum::HashAlgorithm::Fast128;
use crate::a::hash_algorithm_enum::HashAlgorithm::Fast64;

impl HashAlgorithm {
    pub(crate) fn as_text(self) -> &'static str {
        match self {
            Fast64 => "fast_64_bit",
            Fast128 => "fast_128_bit",
            Cryptographic => "cryptographic",
        }
    }
}
