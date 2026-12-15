use crate::a::d_type::DTypeD;
use crate::b::format_error::FormatError;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
use std::clone::Clone;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;
use crate::a::hash_algorithm_enum::HashAlgorithm::Cryptographic;
use crate::a::hash_algorithm_enum::HashAlgorithm::Fast128;
use crate::a::hash_algorithm_enum::HashAlgorithm::Fast64;
use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::PerToken;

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
    odd.hash_algorithm = Cryptographic;
    odd.pooling = PerToken;
    odd.normalization = None;
    odd.storage_dtype = DTypeD::BF16;
    odd.schema_version = 9;
    odd.dimension = 1;
    assert_eq!(IndexHeader::from_kv(& odd.to_kv()), Ok(odd));
    for algorithm in [
        Fast64,
        Fast128,
        Cryptographic,
    ] {
        let mut x = h.clone();
        x.hash_algorithm = algorithm;
        assert_eq!(IndexHeader::from_kv(& x.to_kv()), Ok(x));
    }
    for dtype in [
        DTypeD::F32,
        DTypeD::F16,
        DTypeD::BF16,
        DTypeD::U8,
        DTypeD::U32,
        DTypeD::I64,
    ] {
        let mut x = h.clone();
        x.storage_dtype = dtype;
        assert_eq!(IndexHeader::from_kv(& x.to_kv()), Ok(x));
    }
}
