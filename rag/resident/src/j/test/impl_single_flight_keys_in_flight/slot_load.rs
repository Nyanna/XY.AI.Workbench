use crate::i::flight_completer::FlightCompleter;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use std::option::Option;
use std::string::String;
use std::sync::Mutex;

pub(crate) type SlotLoad = Mutex<Option<FlightCompleter<String, u32, NoClone>>>;
