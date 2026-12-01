use crate::c::combination::Combination;
use crate::a::name::Name;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

impl Combination {
    /// `axis=value` pairs ascending by axis, separated by `", "`; `seq_lens` is not part of it.
    pub(crate) fn to_text(&self) -> String {
        let pairs: Vec<String> = self
            .values
            .iter()
            .map(|(axis, value)| format!("{axis}={value}"))
            .collect();
        pairs.join(", ")
    }
}

#[cfg(test)]
#[path = "test/impl_combination_to_text.rs"]
mod tests;
