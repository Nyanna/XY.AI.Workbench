use crate::h::expansion_control::ExpansionControl;
use std::default::Default;

impl ExpansionControl {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}

#[cfg(test)]
#[path = "test/impl_expansion_control_new.rs"]
mod tests;
