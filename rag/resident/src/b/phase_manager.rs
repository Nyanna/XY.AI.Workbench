use crate::a::attempt_manager::AttemptManager;
use std::sync::Arc;

pub(crate) enum PhaseManager {
    Inactive,
    Initializing(Arc<AttemptManager>),
    Active,
}
