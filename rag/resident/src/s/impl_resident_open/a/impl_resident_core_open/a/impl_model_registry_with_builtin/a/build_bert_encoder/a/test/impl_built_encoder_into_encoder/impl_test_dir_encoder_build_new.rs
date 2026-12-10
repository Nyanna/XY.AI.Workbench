#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::counter_encoder_build::COUNTEREncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::test_dir_encoder_build::TestDirEncoderBuild;
use std::sync::atomic::Ordering;

impl TestDirEncoderBuild {
    pub(crate) fn new() -> TestDirEncoderBuild {
        let n = COUNTEREncoderBuild.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("encoder_build_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirEncoderBuild(path)
    }
}
