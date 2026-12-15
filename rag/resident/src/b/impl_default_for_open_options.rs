use crate::a::open_options::OpenOptionsOpen;
use std::default::Default;

impl Default for OpenOptionsOpen {
    fn default() -> Self {
        OpenOptionsOpen {
            use_mmap: true,
            verify: true,
        }
    }
}
