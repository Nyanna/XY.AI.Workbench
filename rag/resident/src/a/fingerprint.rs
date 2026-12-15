use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::string::String;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fingerprint {
    pub(crate) schema_version: u32,
    pub(crate) subengine: String,
    pub(crate) gpu_name: String,
    pub(crate) compute_capability: String,
    pub(crate) driver_version: String,
    pub(crate) cpu_features: String,
    pub(crate) model_id: String,
    pub(crate) engine_version: String,
    pub(crate) execution: String,
    pub(crate) model_revision: String,
}
