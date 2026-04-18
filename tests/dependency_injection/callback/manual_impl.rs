use std::sync::{Arc, Mutex, Weak};

use kitfox::{
    ArcGetService, ArcWeakGetService, GetService, HasDefaultPreInit, IntoWithHost, NewWithHost,
};

use super::{EventHandler, EventTrigger};

struct LinearEventRecorder {
    recorded_events: Mutex<Vec<u8>>,
    event_trigger: Arc<dyn EventTrigger>,
}
impl EventHandler for LinearEventRecorder {
    fn main(&self, input_events: &[u8]) {
        for &event in input_events {
            self.event_trigger.trigger_event(event);
        }
    }
    fn event_callback(&self, event: u8) {
        self.recorded_events.lock().unwrap().push(event);
    }
    fn get_recorded_events(&self) -> Vec<u8> {
        self.recorded_events.lock().unwrap().clone()
    }
}
impl<'h, Host> NewWithHost<'h, Host> for LinearEventRecorder
where
    Host: GetService<'h, Arc<dyn EventTrigger>>,
{
    fn new_with_host(host: &'h Host) -> Self {
        Self {
            recorded_events: Default::default(),
            event_trigger: host.get_service(),
        }
    }
}
impl<'s> GetService<'s, &'s dyn EventHandler> for LinearEventRecorder {
    fn get_service(&'s self) -> &'s dyn EventHandler {
        self
    }
}
impl<'s> ArcGetService<'s, Arc<dyn EventHandler>> for LinearEventRecorder {
    fn arc_get_service(self: &'s Arc<Self>) -> Arc<dyn EventHandler> {
        self.clone() as Arc<dyn EventHandler>
    }
}
impl<'s> ArcGetService<'s, Weak<dyn EventHandler>> for LinearEventRecorder {
    fn arc_get_service(self: &'s Arc<Self>) -> Weak<dyn EventHandler> {
        Arc::downgrade(self) as Weak<dyn EventHandler>
    }
}
impl<'s> ArcWeakGetService<'s, Weak<dyn EventHandler>> for LinearEventRecorder {
    fn arc_weak_get_service(this: &'s std::sync::Weak<Self>) -> Weak<dyn EventHandler> {
        this.clone() as _
    }
}

struct EventEcho {
    event_handler: Weak<dyn EventHandler>,
}
impl EventTrigger for EventEcho {
    fn trigger_event(&self, event: u8) {
        Weak::upgrade(&self.event_handler)
            .unwrap()
            .event_callback(event);
    }
}
impl<'h, Host> NewWithHost<'h, Host> for EventEcho
where
    Host: GetService<'h, Weak<dyn EventHandler>>,
{
    fn new_with_host(host: &'h Host) -> Self {
        Self {
            event_handler: host.get_service(),
        }
    }
}
impl<'s> ArcGetService<'s, Arc<dyn EventTrigger>> for EventEcho {
    fn arc_get_service(self: &'s Arc<Self>) -> Arc<dyn EventTrigger> {
        self.clone() as _
    }
}

struct LinearEventHost {
    event_handler: Arc<LinearEventRecorder>,
}
impl Default for LinearEventHost {
    fn default() -> Self {
        let preinit_event_handler =
            <Arc<LinearEventRecorder> as HasDefaultPreInit>::DefaultPreInit::new();
        let event_echo = Arc::<EventEcho>::new_with_host(&preinit_event_handler);
        Self {
            event_handler: preinit_event_handler.into_with_host(&event_echo),
        }
    }
}
impl<'s> GetService<'s, &'s dyn EventHandler> for LinearEventHost {
    fn get_service(&'s self) -> &'s dyn EventHandler {
        self.event_handler.get_service()
    }
}

#[test]
fn test_event_recording() {
    let host = LinearEventHost::default();
    let event_handler: &dyn EventHandler = host.get_service();
    event_handler.main(&[1, 2, 3, 4]);
    assert_eq!(event_handler.get_recorded_events(), vec![1, 2, 3, 4]);
}
