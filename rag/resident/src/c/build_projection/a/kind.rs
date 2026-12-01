use std::clone::Clone;
use std::marker::Copy;

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    F32,
    F16,
    Bf16,
}
