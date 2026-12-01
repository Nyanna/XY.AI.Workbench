use crate::d::annotated::Annotated;
use crate::a::fingerprint::Fingerprint;
use crate::c::precision_profile::PrecisionProfile;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CalibrationRecord {
    pub(crate) fingerprint: Fingerprint,
    pub(crate) profiles: Vec<PrecisionProfile>,
    pub(crate) unstable: bool,
    pub(crate) discarded: Vec<Annotated>,
    pub(crate) pruned: Vec<Annotated>,
}
