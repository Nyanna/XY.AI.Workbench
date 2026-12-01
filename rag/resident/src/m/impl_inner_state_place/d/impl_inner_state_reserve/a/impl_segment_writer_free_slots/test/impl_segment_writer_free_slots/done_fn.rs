use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;

pub(crate) fn done() -> Event {
    let (ev, ctl) = Event::mock();
    ctl.complete();
    ev
}
