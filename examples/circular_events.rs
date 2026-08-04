// The hard case: two services that need to hold references to *each
// other*, built with a single, ordinary construction step.
//
// `Recorder` needs to reach the `Trigger` to fire events. Every time the
// `Trigger` fires an event, it needs to call back into the very same
// `Recorder` to log it. Neither can exist without a working handle to the
// other, so there is no order you could construct them in by hand.
//
// The usual Rust fix is `RefCell<Option<Weak<T>>>`: build one side with an
// empty slot, build the other side, then go back and patch the slot in -
// with a runtime `unwrap()` (or a defensive `if let Some`) at every use
// site in case someone forgets the patch step. kitfox's `#[deferred]`
// field does that patching for you, at construction time, so the field is
// simply a `Weak<dyn Trait>` from the moment the struct exists - no
// `Option`, no patch step to forget.

use std::sync::{Arc, Mutex, Weak};

use kitfox::{GetService, HostDefault, NewWithHost};

trait EventTrigger {
    fn fire(&self, event: u8);
}
trait EventRecorder {
    fn process(&self, events: &[u8]);
    fn callback(&self, event: u8);
    fn recorded(&self) -> Vec<u8>;
}

// Fires each incoming event twice, echoing it straight back to the recorder.
#[derive(NewWithHost, GetService)]
#[services(EventTrigger)]
struct Echoer {
    recorder: Weak<dyn EventRecorder>,
}
impl EventTrigger for Echoer {
    fn fire(&self, event: u8) {
        // No Option to unwrap defensively here: by the time any code can
        // call `fire`, the cycle is fully built and the recorder is alive.
        let recorder = self.recorder.upgrade().expect("recorder is alive");
        recorder.callback(event);
        recorder.callback(event);
    }
}

// Sends every event to the trigger, and records whatever comes back.
#[derive(NewWithHost, GetService)]
#[services(EventRecorder)]
struct Recorder {
    #[default]
    log: Mutex<Vec<u8>>,
    trigger: Arc<dyn EventTrigger>,
}
impl EventRecorder for Recorder {
    fn process(&self, events: &[u8]) {
        for &event in events {
            self.trigger.fire(event);
        }
    }
    fn callback(&self, event: u8) {
        self.log.lock().unwrap().push(event);
    }
    fn recorded(&self) -> Vec<u8> {
        self.log.lock().unwrap().clone()
    }
}

// `trigger` is built first, holding a not-yet-valid `Weak` back-reference.
// `#[deferred]` on `recorder` means: build it last, then go back and
// complete that `Weak` handle to point at the real, finished `Recorder`.
// All of this happens inside `AppHost::default()` - by the time it
// returns, the cycle is fully live.
#[derive(GetService, HostDefault)]
struct AppHost {
    #[services(EventTrigger)]
    trigger: Arc<Echoer>,
    #[services(EventRecorder)]
    #[deferred]
    recorder: Arc<Recorder>,
}

fn main() {
    let host = AppHost::default();

    let recorder: &dyn EventRecorder = host.get_service();
    recorder.process(&[1, 2, 3]);

    assert_eq!(recorder.recorded(), vec![1, 1, 2, 2, 3, 3]);
    println!("recorded: {:?}", recorder.recorded());
}
