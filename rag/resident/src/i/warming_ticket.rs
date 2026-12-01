use crate::c::launch_key::LaunchKey;
use crate::h::launcher::Launcher;

/// Ends the warm-up of one key on drop, also when the hook panics.
pub(crate) struct WarmingTicket<'a> {
    pub(crate) launcher: &'a Launcher,
    pub(crate) key: &'a LaunchKey,
    pub(crate) success: bool,
}
