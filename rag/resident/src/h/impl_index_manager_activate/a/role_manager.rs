use crate::a::attempt_manager::AttemptManager;
use std::sync::Arc;

pub(crate) enum RoleManager {
    Done,
    Initializer(Arc<AttemptManager>),
    Waiter(Arc<AttemptManager>),
}
