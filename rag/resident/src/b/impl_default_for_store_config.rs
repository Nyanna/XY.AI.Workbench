use crate::a::store_config::StoreConfig;
use std::default::Default;

impl Default for StoreConfig {
    fn default() -> Self {
        StoreConfig {
            subscriber_buffer: DEFAULT_SUBSCRIBER_BUFFER,
        }
    }
}

const DEFAULT_SUBSCRIBER_BUFFER: usize = 64;
