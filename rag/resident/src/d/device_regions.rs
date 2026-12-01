use crate::a::arena_kind::ArenaKind;
use crate::c::device_region::DeviceRegion;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::Weak;

pub(crate) type DeviceRegions = Arc<Mutex<HashMap<(u32, ArenaKind), Weak<DeviceRegion>>>>;
