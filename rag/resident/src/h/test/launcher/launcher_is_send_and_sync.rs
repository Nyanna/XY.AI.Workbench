use crate::d::launch_error::LaunchError;
use crate::h::launcher::Launcher;
use std::marker::Send;
use std::marker::Sync;
use std::error::Error;

#[test]
fn launcher_is_send_and_sync() {
    fn check<T: Send + Sync>() {}
    fn check_error<T: Send + Sync + Error>() {}
    check::<Launcher>();
    check_error::<LaunchError>();
}
