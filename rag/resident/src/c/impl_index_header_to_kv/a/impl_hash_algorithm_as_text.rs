use crate::a::hash_algorithm_enum::HashAlgorithm;

impl HashAlgorithm {
    pub(crate) fn as_text(self) -> &'static str {
        match self {
            HashAlgorithm::Fast64 => "fast_64_bit",
            HashAlgorithm::Fast128 => "fast_128_bit",
            HashAlgorithm::Cryptographic => "cryptographic",
        }
    }
}
