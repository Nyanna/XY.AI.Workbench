use crate::b::launch_args::LaunchArgs;
use crate::d::launch_error::LaunchError;
use crate::h::launcher::Launcher;
use crate::h::table_guard::TableGuard;
use std::result::Result;

impl Launcher {
    /// Root and epoch of one consistent table version.
    pub(crate) fn current_args(&self) -> Result<LaunchArgs, LaunchError> {
        self.pin().map(|(args, _guard)| args)
    }
}
