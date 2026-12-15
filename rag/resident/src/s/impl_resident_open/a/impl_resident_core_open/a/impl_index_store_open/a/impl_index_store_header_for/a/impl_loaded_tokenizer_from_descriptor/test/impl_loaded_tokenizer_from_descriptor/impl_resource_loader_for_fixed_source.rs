use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::fixed_source::FixedSource;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use std::clone::Clone;
use std::result::Result;
use std::string::String;

impl ResourceLoader<ResolvedNormalization> for FixedSource {
    fn load(&self) -> Result<ResolvedNormalization, String> {
        self.0.clone()
    }
}
