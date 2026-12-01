use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ReportOptions {
    pub(crate) temperature: f32,
}
