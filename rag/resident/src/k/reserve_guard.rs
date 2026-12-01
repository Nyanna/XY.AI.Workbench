use crate::j::vram_manager::VramManager;

/// Resets a reservation that did not finish, so that waiters and later calls retry.
pub(crate) struct ReserveGuard<'a> {
    pub(crate) owner: &'a VramManager,
    pub(crate) armed: bool,
}
