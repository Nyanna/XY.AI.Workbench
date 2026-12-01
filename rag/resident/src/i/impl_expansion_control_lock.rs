use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::notice_sets::NoticeSets;
use crate::a::resource_kind::ResourceKind;
use std::sync::MutexGuard;
use std::sync::PoisonError;

impl ExpansionControl {
    pub(crate) fn lock(&self) -> MutexGuard<'_, NoticeSets> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
