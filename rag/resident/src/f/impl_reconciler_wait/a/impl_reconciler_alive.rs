use crate::e::reconciler::Reconciler;

impl Reconciler {
    pub(crate) fn alive(&self) -> bool {
        self.index.upgrade().is_some()
    }
}
