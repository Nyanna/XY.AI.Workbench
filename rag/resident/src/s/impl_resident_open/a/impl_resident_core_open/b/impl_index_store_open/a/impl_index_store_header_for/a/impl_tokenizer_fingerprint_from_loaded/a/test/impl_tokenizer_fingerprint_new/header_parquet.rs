#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::a::d_type::DType;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;

pub(crate) fn headerParquet(max_stamp: u64) -> IndexHeader {
    let mut h = IndexHeader::from_descriptor(
            &ModelDescriptor::e5_small_repo_default(DType::F16),
            "rev-1",
            TokenizerFingerprint::new(TOKENIZER_FP_ALGORITHM, 0x2a),
            "prep",
        )
        .unwrap();
    h.dimension = DIMParquet;
    h.max_stamp = max_stamp;
    h
}
