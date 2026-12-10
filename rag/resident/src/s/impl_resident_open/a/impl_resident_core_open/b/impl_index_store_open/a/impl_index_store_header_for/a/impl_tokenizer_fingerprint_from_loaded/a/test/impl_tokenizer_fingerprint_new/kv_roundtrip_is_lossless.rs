use crate::a::d_type::DType;
use crate::b::format_error::FormatError;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
use std::clone::Clone;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;

#[test]
fn kv_roundtrip_is_lossless() {
    let h = headerIndex();
    assert_eq!(IndexHeader::from_kv(& h.to_kv()), Ok(h.clone()));
    let mut odd = h.with_max_stamp(u64::MAX);
    odd.model_revision = String::new();
    odd.query_prefix = String::new();
    odd.passage_prefix = " tail \n".to_string();
    odd.preprocessing_id = String::new();
    odd.compute_dtype = "anything, goes=1".to_string();
    odd.hash_algorithm = HashAlgorithm::Cryptographic;
    odd.pooling = Pooling::PerToken;
    odd.normalization = Normalization::None;
    odd.storage_dtype = DType::BF16;
    odd.schema_version = 9;
    odd.dimension = 1;
    assert_eq!(IndexHeader::from_kv(& odd.to_kv()), Ok(odd));
    for algorithm in [
        HashAlgorithm::Fast64,
        HashAlgorithm::Fast128,
        HashAlgorithm::Cryptographic,
    ] {
        let mut x = h.clone();
        x.hash_algorithm = algorithm;
        assert_eq!(IndexHeader::from_kv(& x.to_kv()), Ok(x));
    }
    for dtype in [
        DType::F32,
        DType::F16,
        DType::BF16,
        DType::U8,
        DType::U32,
        DType::I64,
    ] {
        let mut x = h.clone();
        x.storage_dtype = dtype;
        assert_eq!(IndexHeader::from_kv(& x.to_kv()), Ok(x));
    }
}
