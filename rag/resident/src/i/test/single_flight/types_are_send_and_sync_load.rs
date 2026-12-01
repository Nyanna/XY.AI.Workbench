use crate::f::collector_load::CollectorLoad;
use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
use crate::i::single_flight::SingleFlight;
use std::marker::Send;
use std::marker::Sync;
use std::string::String;

#[test]
fn types_are_send_and_syncLoad() {
    fn sync_send<T: Send + Sync>() {}
    fn send<T: Send>() {}
    sync_send::<CollectorLoad<u32>>();
    sync_send::<SingleFlight<String, u32, String>>();
    sync_send::<FlightLoad<u32, String>>();
    send::<FlightCompleter<String, u32, String>>();
}
