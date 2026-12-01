use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct DriverLauncherDriver;

#[cfg(test)]
#[path = "test/driver_launcher_driver.rs"]
mod tests;
