use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::counter_encoder::COUNTEREncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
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
