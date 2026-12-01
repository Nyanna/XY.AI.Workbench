use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
use crate::a::flight_role::FlightRole;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::flights::Flights;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::i::single_flight::SingleFlight;
use std::string::ToString;

#[test]
fn different_keys_are_independent() {
    let sf = Flights::new();
    let a = sf.join_or_start("a".to_string(), |c| std::mem::forget(c));
    let b = sf.join_or_start("b".to_string(), |c| std::mem::forget(c));
    assert_eq!(a.role(), FlightRole::Starter);
    assert_eq!(b.role(), FlightRole::Starter);
    let mut keys = sf.keys_in_flight();
    keys.sort();
    assert_eq!(keys, vec!["a".to_string(), "b".to_string()]);
}
