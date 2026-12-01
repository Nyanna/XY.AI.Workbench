use crate::a::d_type::DType;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_storage_dtype::KEY_STORAGE_DTYPE;
use crate::a::mismatch::Mismatch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::fingerprint_index::fingerprintIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::keys::keys;
use std::ops::Index;

#[test]
fn from_descriptor_rejects_non_f16_storage() {
    let mut d = descriptorIndex();
    d.storage_dtype = DType::F32;
    let m = incompatibleIndex(IndexHeader::from_descriptor(&d, "r", fingerprintIndex(), ""));
    assert_eq!(keys(& m), [KEY_STORAGE_DTYPE]);
    assert_eq!(m[0].expected, "F16");
    assert_eq!(m[0].found, "F32");
}
