#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::fixed_source::FixedSource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::unicode_form::UnicodeForm;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_tokenizer::baseTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::ids_tokenizer::idsTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn loader_applies_normalization_source() {
    let n = ResolvedNormalization {
        unicode_form: UnicodeForm::None,
        lowercase: true,
        strip_accents: false,
    };
    let loader = TokenizerLoader::from_tokenizer(baseTokenizer(), "mem".to_string(), schema(), 4)
        .with_normalization(Arc::new(FixedSource(Ok(n))));
    let t = loader.load().unwrap();
    assert_eq!(t.normalization(), n);
    assert_eq!(idsTokenizer(& t, "HELLO"), vec![2]);
}
