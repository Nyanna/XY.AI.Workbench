use crate::e::load_manager::LoadManager;
use crate::a::load_policy::LoadPolicy;

impl LoadManager {
    pub(crate) fn policy(&self) -> LoadPolicy {
        self.policy
    }
}
