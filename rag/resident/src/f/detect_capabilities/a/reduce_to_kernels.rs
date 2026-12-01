use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use log::info;
use log::warn;
use std::clone::Clone;
use std::option::Option::Some;

pub(crate) fn reduce_to_kernels(
    caps: CapabilitySet,
    kernels: &CapabilitySet,
    subengine: &str,
) -> CapabilitySet {
    let mut out = CapabilitySet::new();
    for axis in caps.axes() {
        let Some(have) = caps.values(axis) else {
            continue;
        };
        let Some(known) = kernels.values(axis) else {
            for value in have {
                out.add(axis.clone(), value.clone());
            }
            continue;
        };
        let mut kept = 0usize;
        for value in have {
            if known.contains(value) {
                out.add(axis.clone(), value.clone());
                kept += 1;
            } else {
                info!(
                    "capability removed subengine={subengine} axis={axis} value={value}: no kernel"
                );
            }
        }
        if kept == 0 {
            warn!("capability axis removed subengine={subengine} axis={axis}: no kernel");
        }
    }
    out
}
