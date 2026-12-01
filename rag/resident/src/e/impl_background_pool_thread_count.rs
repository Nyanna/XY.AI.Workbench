use crate::d::background_pool::BackgroundPool;

impl BackgroundPool {
    pub(crate) fn thread_count(&self) -> usize {
        self.threads
    }
}
