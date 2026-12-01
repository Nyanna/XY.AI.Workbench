use crate::e::retired_manifest::RetiredManifest;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) type RetireQueue = Mutex<Vec<RetiredManifest>>;
