use crate::a::attempt_manager::AttemptManager;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::e::state_manager::StateManager;
use crate::b::manager_error::ManagerError::InitFailed;
use crate::b::phase_manager::PhaseManager::Active;
use crate::b::phase_manager::PhaseManager::Inactive;
use crate::b::phase_manager::PhaseManager::Initializing;
use crate::h::impl_index_manager_activate::a::role_manager::RoleManager::Done as RoleManagerDone;
use crate::h::impl_index_manager_activate::a::role_manager::RoleManager::Initializer as RoleManagerInitializer;
use crate::h::impl_index_manager_activate::a::role_manager::RoleManager::Waiter as RoleManagerWaiter;
use std::clone::Clone;
use std::ops::FnOnce;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl IndexManager {
    pub(crate) fn activate<F>(&self, init: F) -> Result<(), ManagerError>
    where
        F: FnOnce(&Arc<dyn Index>) -> Result<(), String>,
    {
        let (index, role) = {
            let mut state = self.lock();
            let index = state.index.clone().ok_or_else(|| self.unavailable())?;
            let role = match &state.phase {
                Active => RoleManagerDone,
                Initializing(attempt) => RoleManagerWaiter(Arc::clone(attempt)),
                Inactive => {
                    let attempt = AttemptManager::new();
                    state.phase = Initializing(Arc::clone(&attempt));
                    RoleManagerInitializer(attempt)
                }
            };
            (index, role)
        };
        let failed = |reason: String| InitFailed {
            index_id: self.index_id.clone(),
            reason,
        };
        match role {
            RoleManagerDone => Ok(()),
            RoleManagerWaiter(attempt) => attempt.wait().map_err(failed),
            RoleManagerInitializer(attempt) => {
                let outcome = match catch_unwind(AssertUnwindSafe(|| init(&index))) {
                    Ok(result) => result,
                    Err(_) => Err("init panicked".to_string()),
                };
                {
                    let mut state = self.lock();
                    state.phase = if outcome.is_ok() {
                        Active
                    } else {
                        Inactive
                    };
                }
                attempt.finish(outcome.clone());
                outcome.map_err(failed)
            }
        }
    }
}
