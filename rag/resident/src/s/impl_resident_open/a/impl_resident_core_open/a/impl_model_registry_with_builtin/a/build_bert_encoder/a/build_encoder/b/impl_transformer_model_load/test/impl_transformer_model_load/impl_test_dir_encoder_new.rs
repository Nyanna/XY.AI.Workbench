use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::counter_encoder::COUNTEREncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use std::sync::atomic::Ordering;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::sync::atomic::Ordering::SeqCst;

impl TestDirEncoder {
    pub(crate) fn new() -> TestDirEncoder {
        let n = COUNTEREncoder.fetch_add(1, SeqCst);
        let path = temp_dir()
            .join(format!("encoder_interface_{}_{n}", std::process::id()));
        create_dir_all(&path).unwrap();
        TestDirEncoder(path)
    }
}
