use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::counter_transformer::COUNTERTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_transformer::TestDirTransformer;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::sync::atomic::Ordering::SeqCst;

impl TestDirTransformer {
    pub(crate) fn new() -> TestDirTransformer {
        let n = COUNTERTransformer.fetch_add(1, SeqCst);
        let path = temp_dir()
            .join(format!("transformer_model_{}_{n}", std::process::id()));
        create_dir_all(&path).unwrap();
        TestDirTransformer(path)
    }
}
