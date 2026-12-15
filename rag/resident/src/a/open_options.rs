use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct OpenOptionsOpen {
    pub(crate) use_mmap: bool,
    pub(crate) verify: bool,
}
