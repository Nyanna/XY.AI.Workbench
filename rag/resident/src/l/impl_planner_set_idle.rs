use crate::b::idle_notification::IdleNotification;
use crate::k::planner::Planner;
use crate::a::lock::lock;
use std::ops::DerefMut;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Replaces the idle notification used by expansions that start afterwards.
    pub(crate) fn set_idle(&self, idle: IdleNotification) {
        *lock(&self.idle) = idle;
    }
}
