use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::e::load_manager::LoadManager;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::b::lru_map::LruMap;
use crate::a::slot_load_strategy::SlotLoadStrategy;
use crate::c::state_load_strategy::StateLoadStrategy;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use crate::g::impl_load_manager_plan::a::prune_resident::prune_resident;
use std::collections::HashSet;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Deref;
use std::vec::Vec;

impl LoadManager {
    /// Like `plan_loads`, minus segments (and their entries) that are already resident.
    pub(crate) fn plan(&self, set: &EntrySet, access: Access) -> Vec<LoadPlan> {
        let plans = plan_loads(set, access, &*self.geometry, &self.policy);
        let resident: HashSet<u64> = self
            .lock()
            .segments
            .slots
            .keys()
            .copied()
            .collect();
        if resident.is_empty() {
            return plans;
        }
        plans
            .into_iter()
            .filter_map(|p| prune_resident(p, &resident, &*self.geometry))
            .collect()
    }
}
