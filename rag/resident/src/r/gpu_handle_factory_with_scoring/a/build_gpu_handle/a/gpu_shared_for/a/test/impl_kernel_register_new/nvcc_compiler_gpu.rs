use std::path::PathBuf;

pub(crate) struct NvccCompilerGpu {
        pub(crate) nvcc: PathBuf,
        pub(crate) dir: PathBuf,
    }
