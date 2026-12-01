use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum UnicodeForm {
    #[default]
    None,
    Nfc,
    Nfd,
    Nfkc,
    Nfkd,
}
