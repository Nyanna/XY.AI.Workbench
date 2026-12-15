use crate::b::axis_capability::AxisCapability;
use crate::c::capability_error::CapabilityError;
use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use serde::Deserialize;
use serde::Deserializer;
use serde::de::Error;
use std::clone::Clone;
use std::collections::BTreeMap;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::c::capability_error::CapabilityError::EmptyValueSet;

impl<'de> Deserialize<'de> for CapabilitySet {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = BTreeMap::<AxisCapability, Vec<ValueCapability>>::deserialize(d)?;
        let mut set = CapabilitySet::new();
        for (axis, vals) in raw {
            if vals.is_empty() {
                return Err(
                    D::Error::custom(EmptyValueSet {
                        axis,
                    }),
                );
            }
            for v in vals {
                set.add(axis.clone(), v);
            }
        }
        Ok(set)
    }
}
