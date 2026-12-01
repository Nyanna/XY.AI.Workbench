use crate::a::attempt_manager::AttemptManager;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::b::phase_manager::PhaseManager;
use crate::e::state_manager::StateManager;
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
                PhaseManager::Active => RoleManager::Done,
                PhaseManager::Initializing(attempt) => RoleManager::Waiter(Arc::clone(attempt)),
                PhaseManager::Inactive => {
                    let attempt = AttemptManager::new();
                    state.phase = PhaseManager::Initializing(Arc::clone(&attempt));
                    RoleManager::Initializer(attempt)
                }
            };
            (index, role)
        };
        let failed = |reason: String| ManagerError::InitFailed {
            index_id: self.index_id.clone(),
            reason,
        };
        match role {
            RoleManager::Done => Ok(()),
            RoleManager::Waiter(attempt) => attempt.wait().map_err(failed),
            RoleManager::Initializer(attempt) => {
                let outcome = match catch_unwind(AssertUnwindSafe(|| init(&index))) {
                    Ok(result) => result,
                    Err(_) => Err("init panicked".to_string()),
                };
                {
                    let mut state = self.lock();
                    state.phase = if outcome.is_ok() {
                        PhaseManager::Active
                    } else {
                        PhaseManager::Inactive
                    };
                }
                attempt.finish(outcome.clone());
                outcome.map_err(failed)
            }
        }
    }
}

pub(crate) enum RoleManager {
    Done,
    Initializer(Arc<AttemptManager>),
    Waiter(Arc<AttemptManager>),
}
