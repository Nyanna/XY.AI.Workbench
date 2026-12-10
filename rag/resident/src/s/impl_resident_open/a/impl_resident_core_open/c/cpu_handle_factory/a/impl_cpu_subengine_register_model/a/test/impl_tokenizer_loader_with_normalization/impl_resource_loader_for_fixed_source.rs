#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::fixed_source::FixedSource;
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
