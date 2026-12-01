use crate::i::flight_completer::FlightCompleter;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::slot_load::SlotLoad;
use std::ops::DerefMut;
use std::ops::FnOnce;
use std::option::Option::Some;
use std::string::String;

pub(crate) fn park(slot: &SlotLoad) -> impl FnOnce(FlightCompleter<String, u32, NoClone>) + '_ {
    move |completer| *slot.lock().unwrap() = Some(completer)
}
