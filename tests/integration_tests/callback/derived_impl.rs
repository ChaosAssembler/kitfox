use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, Weak},
};

use kitfox::{GetService, HostDefault, NewWithHost};

use super::{EventHandler, EventTrigger};

#[derive(NewWithHost, GetService)]
#[services(EventHandler)]
struct ReverseEventRecorder {
    #[default]
    recorded_events: Mutex<VecDeque<u8>>,
    event_trigger: Arc<dyn EventTrigger>,
}
impl EventHandler for ReverseEventRecorder {
    fn main(&self, input_events: &[u8]) {
        for &event in input_events {
            self.event_trigger.trigger_event(event);
        }
    }

    fn event_callback(&self, event: u8) {
        self.recorded_events.lock().unwrap().push_front(event);
    }

    fn get_recorded_events(&self) -> Vec<u8> {
        self.recorded_events
            .lock()
            .unwrap()
            .iter()
            .copied()
            .collect()
    }
}

#[derive(GetService, NewWithHost)]
#[services(EventTrigger)]
struct EventDuplicator {
    event_handler: Weak<dyn EventHandler>,
}
impl EventTrigger for EventDuplicator {
    fn trigger_event(&self, event: u8) {
        let event_handler = Weak::upgrade(&self.event_handler).unwrap();
        event_handler.event_callback(event);
        event_handler.event_callback(event);
    }
}

#[derive(GetService, HostDefault)]
struct DuplicateReversingEventHost {
    #[services(EventTrigger)]
    event_trigger: Arc<EventDuplicator>,
    #[services(EventHandler)]
    #[deferred]
    event_handler: Arc<ReverseEventRecorder>,
}

#[test]
fn test_event_recording() {
    let host = DuplicateReversingEventHost::default();
    let event_handler: &dyn EventHandler = host.get_service();
    event_handler.main(&[1, 2, 3, 4]);
    assert_eq!(
        event_handler.get_recorded_events(),
        vec![4, 4, 3, 3, 2, 2, 1, 1]
    );
}
