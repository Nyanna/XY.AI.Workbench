use crate::d::index::Index;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use std::sync::Weak;

pub(crate) struct Reconciler {
    pub(crate) index: Weak<dyn Index>,
    pub(crate) observer: StampObserver,
    pub(crate) seen: Stamp,
}

#[cfg(test)]
#[path = "test/reconciler.rs"]
mod tests;
