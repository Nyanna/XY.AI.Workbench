use crate::d::residency_directory::ResidencyDirectory;
use std::default::Default;

impl ResidencyDirectory {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}

#[cfg(test)]
#[path = "test/impl_residency_directory_new.rs"]
mod tests;
