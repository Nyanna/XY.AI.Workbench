#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::counter_transformer::COUNTERTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_transformer::TestDirTransformer;
use std::sync::atomic::Ordering;

impl TestDirTransformer {
    pub(crate) fn new() -> TestDirTransformer {
        let n = COUNTERTransformer.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("transformer_model_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirTransformer(path)
    }
}
