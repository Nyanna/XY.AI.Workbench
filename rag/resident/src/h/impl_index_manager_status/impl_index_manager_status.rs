use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
use crate::b::phase_manager::PhaseManager;
use crate::a::stamp::Stamp;
use crate::e::state_manager::StateManager;
use std::clone::Clone;

impl IndexManager {
    pub(crate) fn status(&self) -> ManagerStatus {
        let (index, active) = {
            let state = self.lock();
            (state.index.clone(), matches!(state.phase, PhaseManager::Active))
        };
        ManagerStatus {
            index_id: self.index_id.clone(),
            attached: index.is_some(),
            active,
            resident_entries: index.map_or(0, |i| i.stamps().len()),
        }
    }
}
