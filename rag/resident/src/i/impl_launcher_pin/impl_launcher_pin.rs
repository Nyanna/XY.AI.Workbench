use crate::b::launch_args::LaunchArgs;
use crate::d::launch_error::LaunchError;
use crate::h::launcher::Launcher;
use crate::a::root_sentinel::ROOT_SENTINEL;
use crate::a::reader_id::ReaderId;
use crate::h::table_guard::TableGuard;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::table_swap_error::TableSwapError::NoTable;
use crate::d::launch_error::LaunchError::Table;

impl Launcher {
    pub(crate) fn pin(&self) -> Result<(LaunchArgs, Option<TableGuard<'_>>), LaunchError> {
        match self.swap.acquire(self.reader) {
            Ok(guard) => {
                let args = LaunchArgs {
                    root: guard.root(),
                    epoch: guard.epoch(),
                };
                Ok((args, Some(guard)))
            }
            Err(NoTable) => {
                Ok((
                    LaunchArgs {
                        root: ROOT_SENTINEL,
                        epoch: 0,
                    },
                    None,
                ))
            }
            Err(err) => Err(Table(err)),
        }
    }
}
