use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::oneshot::tests::counter_encoder::COUNTEREncoder;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::oneshot::tests::test_dir_encoder::TestDirEncoder;
use std::sync::atomic::Ordering;

impl TestDirEncoder {
    pub(crate) fn new() -> TestDirEncoder {
        let n = COUNTEREncoder.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("encoder_interface_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirEncoder(path)
    }
}
