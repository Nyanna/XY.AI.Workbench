use crate::a::open_options::OpenOptions;
use std::default::Default;

impl Default for OpenOptions {
    fn default() -> Self {
        OpenOptions {
            use_mmap: true,
            verify: true,
        }
    }
}
