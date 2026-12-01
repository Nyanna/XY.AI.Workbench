#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::i::single_flight::SingleFlight;
use std::string::String;

pub(crate) type Flights = SingleFlight<String, u32, NoClone>;
