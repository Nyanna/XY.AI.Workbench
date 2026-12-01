use crate::a::extensions::Extensions;
use std::default::Default;

impl Extensions {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}

#[cfg(test)]
#[path = "test/impl_extensions_new.rs"]
mod tests;
