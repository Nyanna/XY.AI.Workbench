use crate::c::access_region::AccessRegion;
use crate::b::region_handle::RegionHandle;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option;

pub(crate) type ResolveFn = dyn Fn(&RegionHandle) -> Option<AccessRegion> + Send + Sync;
