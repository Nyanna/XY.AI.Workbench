use std::clone::Clone;
use std::marker::Copy;

#[derive(Clone, Copy)]
pub(crate) enum NotifyMode {
    Store,
    Immediate,
    Fail,
}
