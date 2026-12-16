use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;

pub(crate) fn done_event() -> Event {
    let (event, control) = Event::mock();
    control.complete();
    event
}
