use crate::d::background_pool::BackgroundPool;

impl BackgroundPool {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
}
