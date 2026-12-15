use crate::a::open_options_open::OpenOptionsOpen;
use std::default::Default;

impl Default for OpenOptionsOpen {
    fn default() -> Self {
        OpenOptionsOpen {
            use_mmap: true,
            verify: true,
        }
    }
}
