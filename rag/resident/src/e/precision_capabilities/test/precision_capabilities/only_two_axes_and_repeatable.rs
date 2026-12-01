use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
#[cfg(test)]
use crate::e::precision_capabilities::precision_capabilities::tests::kinds::KINDS;
use crate::a::name::Name;
use crate::c::operands::operands;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
use crate::c::scoring_fn::scoring;
use std::iter::Iterator;

#[test]
fn only_two_axes_and_repeatable() {
    for k in KINDS {
        let c = precision_capabilities(k);
        assert_eq!(c.axes().count(), 2);
        assert_eq!(c.values(&crate::c::operands::operands()), c.values(&crate::c::scoring_fn::scoring()));
        assert_eq!(c, precision_capabilities(k));
    }
}
