use crate::d::index::Index;
use crate::e::reconciler::Reconciler;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use std::sync::Arc;

impl Reconciler {
    pub(crate) fn new(index: &Arc<dyn Index>) -> Reconciler {
        let observer = index.subscribe();
        let seen = observer.current();
        Reconciler {
            index: Arc::downgrade(index),
            observer,
            seen,
        }
    }
}
