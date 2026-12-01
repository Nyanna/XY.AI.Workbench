use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TargetCalibration {
    pub(crate) subengine: String,
    pub(crate) model_id: String,
}
