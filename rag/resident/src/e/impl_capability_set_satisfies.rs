use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::d::requirements::Requirements;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;

impl CapabilitySet {
    /// True iff every (axis, value) of `req` is contained in self.
    pub(crate) fn satisfies(&self, req: &Requirements) -> bool {
        req.0
            .iter()
            .all(|(axis, vals)| match self.0.get(axis) {
                Some(have) => vals.is_subset(have),
                None => false,
            })
    }
}
