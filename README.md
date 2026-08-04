# kitfox

Compile-time dependency injection for Rust — including the one case every
other approach struggles with: services that need to reference **each
other**.

Rust makes you build values in a strict order, but real applications don't
have a strict order — a logger needs to be reachable from everywhere, a
cache needs to invalidate through an event bus, an event bus needs to call
back into whatever's listening to it. The usual fix for a pair like that is
`RefCell<Option<Weak<T>>>`: build one side with an empty slot, build the
other side, then go back and patch the slot in — with a runtime `unwrap()`
(or a nervous `if let Some`) at every call site, in case the patch step
gets missed.

kitfox builds the whole graph — cycles included — in one ordinary
construction step, resolved and type-checked entirely at compile time. No
service registry, no `Box<dyn Any>`, no string keys, and (in your code, at
least) no `unsafe`.

## The cycle, safely

```rust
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
}
```

`Echoer` and `Recorder` don't know or care which one gets built first —
`#[derive(HostDefault)]` works that out, and `#[deferred]` makes the
back-reference sound without a single `Option` in sight. Run it yourself:

```sh
cargo run --example circular_events
```

## What else you get

- **Automatic wiring** — `#[derive(HostDefault)]` builds your whole object
  graph in the right order via lazy fields, so adding or reordering a
  dependency never means re-threading a chain of constructor calls by hand.
- **Swappable implementations** — services are requested by trait
  (`#[service]` + `#[derive(GetService)]`), so a consumer never names a
  concrete type. Change one field in the host and every caller picks up
  the new implementation, untouched.
- **Testable by construction** — the `#[host(...)]` attribute lets library
  code depend on "anything that provides these services" instead of a
  concrete struct, and `scope!` builds a throwaway container for a single
  test without a full host.
- **Zero-cost** — everything resolves through ordinary generic trait
  impls. There's no runtime registry or reflection; the compiler inlines
  what a hand-written version would have looked like anyway.
- **Works on stable Rust.** A handful of optional, off-by-default features
  unlock nightly-only refinements for advanced use — see the guide for
  when they're worth it.

## Getting started

kitfox isn't published to crates.io yet — it's early-stage (`0.1.0`) and
still actively evolving. Point Cargo at the repository directly:

```toml
[dependencies]
kitfox = { git = "https://github.com/ChaosAssembler/kitfox" }
```

Then read the [full guide](docs/GUIDE.md) for a walkthrough of every
feature, or browse [`examples/`](examples/) for runnable, verified code —
including the one above (`cargo run --example circular_events`).
