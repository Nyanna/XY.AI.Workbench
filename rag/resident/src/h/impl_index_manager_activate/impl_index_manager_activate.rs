use RoleManager::Done;
use RoleManager::Initializer;
use RoleManager::Waiter;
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
                Active => Done,
                Initializing(attempt) => Waiter(Arc::clone(attempt)),
                Inactive => {
                    let attempt = AttemptManager::new();
                    state.phase = Initializing(Arc::clone(&attempt));
                    Initializer(attempt)
                }
            };
            (index, role)
        };
        let failed = |reason: String| InitFailed {
            index_id: self.index_id.clone(),
            reason,
        };
        match role {
            Done => Ok(()),
            Waiter(attempt) => attempt.wait().map_err(failed),
            Initializer(attempt) => {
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

pub(crate) enum RoleManager {
    Done,
    Initializer(Arc<AttemptManager>),
    Waiter(Arc<AttemptManager>),
}
