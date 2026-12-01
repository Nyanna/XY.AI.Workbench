use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_pooling::KEY_POOLING;
use crate::a::mismatch::Mismatch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::pooling::Pooling;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::fingerprint_index::fingerprintIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::keys::keys;

#[test]
fn from_descriptor_rejects_cls_pooling() {
    let mut d = descriptorIndex();
    d.pooling = Pooling::Cls;
    let m = incompatibleIndex(IndexHeader::from_descriptor(&d, "r", fingerprintIndex(), ""));
    assert_eq!(keys(& m), [KEY_POOLING]);
}
