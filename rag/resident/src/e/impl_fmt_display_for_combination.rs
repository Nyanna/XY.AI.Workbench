use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::c::combination::Combination;
use std::fmt;

impl Display for Combination {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(&self.to_text())
    }
}
