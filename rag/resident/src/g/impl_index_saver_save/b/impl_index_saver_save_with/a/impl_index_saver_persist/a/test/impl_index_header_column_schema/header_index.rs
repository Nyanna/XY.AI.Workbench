use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::fingerprint_index::fingerprintIndex;

pub(crate) fn headerIndex() -> IndexHeader {
    IndexHeader::from_descriptor(&descriptorIndex(), "rev-1", fingerprintIndex(), "prep").unwrap()
}
