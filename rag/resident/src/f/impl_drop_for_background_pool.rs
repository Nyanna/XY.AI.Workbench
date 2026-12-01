use crate::d::background_pool::BackgroundPool;
use std::ops::Drop;

impl Drop for BackgroundPool {
    fn drop(&mut self) {
        self.shutdown();
    }
}
