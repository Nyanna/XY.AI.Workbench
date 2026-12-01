use crate::a::in_flight_key::InFlightKey;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct InFlightGuard {
    pub(crate) set: Arc<Mutex<HashSet<InFlightKey>>>,
    pub(crate) key: InFlightKey,
}
