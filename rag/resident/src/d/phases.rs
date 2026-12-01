use crate::c::launch_key::LaunchKey;
use std::collections::HashSet;
use std::default::Default;

#[derive(Default)]
pub(crate) struct Phases {
    pub(crate) warm: HashSet<LaunchKey>,
    pub(crate) warming: HashSet<LaunchKey>,
}
