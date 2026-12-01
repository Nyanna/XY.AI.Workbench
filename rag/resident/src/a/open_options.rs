use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct OpenOptions {
    pub(crate) use_mmap: bool,
    pub(crate) verify: bool,
}
